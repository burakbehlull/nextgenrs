//! Client implementation

use crate::error::{Error, Result};
use crate::gateway::{Gateway, GatewayEvent};
use crate::handlers::{ButtonHandler, HybridCommand, ModalHandler, PrefixCommand, Registry, SelectHandler, SlashCommand};
use crate::rest::RestClient;
use crate::structures::{Channel, Context, Guild, Interaction, Message, User};
use crate::types::{raw::PresenceData, Intents};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Main application client
pub struct App {
    /// REST API client
    pub rest: Arc<RestClient>,
    /// Gateway connection
    gateway: Option<Gateway>,
    /// Bot user
    pub user: Arc<RwLock<Option<User>>>,
    /// Guild cache
    pub guilds: Arc<RwLock<HashMap<String, Guild>>>,
    /// Channel cache
    pub channels: Arc<RwLock<HashMap<String, Channel>>>,
    /// User cache
    pub users: Arc<RwLock<HashMap<String, User>>>,
    /// Bot token
    token: Option<String>,
    /// Gateway intents
    intents: Intents,
    /// Presence data
    presence: Option<PresenceData>,
    /// Command and handler registry
    pub registry: Arc<RwLock<Registry>>,
    /// Prefix for prefix commands
    prefix: String,
}

impl App {
    /// Create a new App instance
    pub fn new() -> Self {
        Self {
            rest: Arc::new(RestClient::new()),
            gateway: None,
            user: Arc::new(RwLock::new(None)),
            guilds: Arc::new(RwLock::new(HashMap::new())),
            channels: Arc::new(RwLock::new(HashMap::new())),
            users: Arc::new(RwLock::new(HashMap::new())),
            token: None,
            intents: Intents::ALL,
            presence: None,
            registry: Arc::new(RwLock::new(Registry::new())),
            prefix: "!".to_string(),
        }
    }

    /// Set the gateway intents
    pub fn intents(mut self, intents: Intents) -> Self {
        self.intents = intents;
        self
    }

    /// Set the bot presence
    pub fn presence(mut self, presence: PresenceData) -> Self {
        self.presence = Some(presence);
        self
    }

    /// Set the prefix for prefix commands
    pub fn prefix(mut self, prefix: impl Into<String>) -> Self {
        self.prefix = prefix.into();
        self
    }

    /// Register a slash command
    pub fn command(self, command: impl SlashCommand + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_slash_command(Arc::new(command));
        });
        self
    }

    /// Register a prefix command
    pub fn prefix_command(self, command: impl PrefixCommand + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_prefix_command(Arc::new(command));
        });
        self
    }

    /// Register a hybrid command
    pub fn hybrid_command(self, command: impl HybridCommand + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_hybrid_command(Arc::new(command));
        });
        self
    }

    /// Register a button handler
    pub fn button(self, handler: impl ButtonHandler + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_button_handler(Arc::new(handler));
        });
        self
    }

    /// Register a modal handler
    pub fn modal(self, handler: impl ModalHandler + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_modal_handler(Arc::new(handler));
        });
        self
    }

    /// Register a select menu handler
    pub fn select(self, handler: impl SelectHandler + 'static) -> Self {
        let registry = self.registry.clone();
        tokio::spawn(async move {
            let mut reg = registry.write().await;
            reg.register_select_handler(Arc::new(handler));
        });
        self
    }

    /// Run the bot with the given token
    pub async fn run(&mut self, token: &str) -> Result<()> {
        // Validate and store token
        let token = if token.starts_with("Bot ") {
            token[4..].to_string()
        } else {
            token.to_string()
        };

        if token.trim().is_empty() {
            return Err(Error::InvalidToken);
        }

        self.token = Some(token.clone());

        // Set token for REST client
        self.rest.set_token(&token).await;

        // Create and connect gateway
        let gateway = Gateway::new(token, self.intents.bits(), self.presence.clone());

        gateway.connect().await?;
        self.gateway = Some(gateway);

        tracing::info!("🦀 nextgenrs bot started!");

        // Event loop
        self.event_loop().await?;

        Ok(())
    }

    async fn event_loop(&mut self) -> Result<()> {
        loop {
            if let Some(ref gateway) = self.gateway {
                if let Some(event) = gateway.next_event().await {
                    match event {
                        GatewayEvent::Dispatch(event_name, data) => {
                            self.handle_dispatch(&event_name, data).await;
                        }
                        GatewayEvent::Error(err) => {
                            tracing::error!("Gateway error: {}", err);
                        }
                        GatewayEvent::Connected => {
                            tracing::info!("Gateway connected");
                        }
                        GatewayEvent::Disconnected => {
                            tracing::warn!("Gateway disconnected");
                            break;
                        }
                    }
                }
            } else {
                break;
            }
        }

        Ok(())
    }

    async fn handle_dispatch(&mut self, event_name: &str, data: serde_json::Value) {
        tracing::debug!("Event: {}", event_name);

        match event_name {
            "READY" => {
                if let Ok(ready_data) = serde_json::from_value::<crate::types::raw::RawUser>(
                    data.get("user").cloned().unwrap_or_default(),
                ) {
                    let user = User::from_raw(ready_data);
                    tracing::info!("✅ Logged in as {}", user.tag());

                    let mut u = self.user.write().await;
                    *u = Some(user.clone());

                    // Register slash commands with Discord
                    if let Some(app_id) = data.get("application").and_then(|a| a.get("id")).and_then(|id| id.as_str()) {
                        self.register_slash_commands(app_id).await.ok();
                    }
                }
            }

            "MESSAGE_CREATE" => {
                if let Ok(raw_message) = serde_json::from_value::<crate::types::raw::RawMessage>(data.clone()) {
                    let message = Message::from_raw(raw_message, self.rest.clone());
                    
                    // Ignore bot messages
                    if message.author.bot {
                        return;
                    }

                    // Check for prefix commands
                    let content = &message.content;
                    if content.starts_with(&self.prefix) {
                        let without_prefix = &content[self.prefix.len()..];
                        let parts: Vec<&str> = without_prefix.split_whitespace().collect();
                        
                        if let Some(command_name) = parts.first() {
                            let args: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();
                            
                            let ctx = Context::from_message(message.clone(), args.clone());
                            let registry = self.registry.read().await;
                            
                            if let Err(e) = registry.execute_prefix_command(command_name, &ctx, args).await {
                                tracing::error!("Error executing prefix command: {}", e);
                            }
                        }
                    }
                }
            }

            "INTERACTION_CREATE" => {
                if let Ok(raw_interaction) = serde_json::from_value::<crate::types::raw::RawInteraction>(data) {
                    let interaction = Interaction::from_raw(raw_interaction, self.rest.clone());
                    let ctx = Context::from_interaction(interaction.clone());
                    let registry = self.registry.read().await;

                    match interaction.interaction_type {
                        2 => {
                            // Application Command (Slash Command)
                            if let Some(command_name) = &interaction.command_name {
                                if let Err(e) = registry.execute_slash_command(command_name, &ctx).await {
                                    tracing::error!("Error executing slash command: {}", e);
                                }
                            }
                        }
                        3 => {
                            // Message Component (Button/Select)
                            if let Some(custom_id) = &interaction.custom_id {
                                // Check if it's a select menu (has values in data)
                                if let Some(data) = &interaction.data {
                                    if let Some(values) = data.get("values").and_then(|v| v.as_array()) {
                                        let values: Vec<String> = values.iter()
                                            .filter_map(|v| v.as_str().map(String::from))
                                            .collect();
                                        
                                        if let Err(e) = registry.execute_select_handler(custom_id, &ctx, values).await {
                                            tracing::error!("Error executing select handler: {}", e);
                                        }
                                        return;
                                    }
                                }
                                
                                // Otherwise it's a button
                                if let Err(e) = registry.execute_button_handler(custom_id, &ctx).await {
                                    tracing::error!("Error executing button handler: {}", e);
                                }
                            }
                        }
                        5 => {
                            // Modal Submit
                            if let Some(custom_id) = &interaction.custom_id {
                                if let Err(e) = registry.execute_modal_handler(custom_id, &ctx).await {
                                    tracing::error!("Error executing modal handler: {}", e);
                                }
                            }
                        }
                        _ => {
                            tracing::debug!("Unhandled interaction type: {}", interaction.interaction_type);
                        }
                    }
                }
            }

            "GUILD_CREATE" => {
                tracing::debug!("Guild available");
                // Handle guild creation
            }

            _ => {
                tracing::trace!("Unhandled event: {}", event_name);
            }
        }
    }

    /// Update the bot's presence
    pub async fn set_presence(&mut self, presence: PresenceData) -> Result<()> {
        if let Some(gateway) = &self.gateway {
            gateway.update_presence(presence.clone()).await?;
        }
        self.presence = Some(presence);
        Ok(())
    }

    /// Get the bot user
    pub async fn get_user(&self) -> Option<User> {
        self.user.read().await.clone()
    }

    /// Register slash commands with Discord
    async fn register_slash_commands(&self, application_id: &str) -> Result<()> {
        let registry = self.registry.read().await;
        let commands = registry.get_all_slash_commands();

        if commands.is_empty() {
            tracing::debug!("No slash commands to register");
            return Ok(());
        }

        tracing::info!("Registering {} slash commands...", commands.len());

        // Register globally
        self.rest
            .request_no_response(
                reqwest::Method::PUT,
                &format!("/applications/{}/commands", application_id),
                Some(serde_json::json!(commands)),
            )
            .await?;

        tracing::info!("✅ Slash commands registered successfully");
        Ok(())
    }
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_creation() {
        let app = App::new();
        assert!(app.token.is_none());
        assert_eq!(app.intents.bits(), Intents::ALL.bits());
    }

    #[test]
    fn test_app_intents() {
        let app = App::new().intents(Intents::GUILDS | Intents::GUILD_MESSAGES);
        assert!(app.intents.contains(Intents::GUILDS));
        assert!(app.intents.contains(Intents::GUILD_MESSAGES));
    }
}
