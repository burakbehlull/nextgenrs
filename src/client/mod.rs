//! Client implementation

use crate::error::{Error, Result};
use crate::gateway::{Gateway, GatewayEvent};
use crate::rest::RestClient;
use crate::structures::{Channel, Guild, User};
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
                    *u = Some(user);
                }
            }

            "MESSAGE_CREATE" => {
                tracing::debug!("Message created");
                // Handle message creation
            }

            "INTERACTION_CREATE" => {
                tracing::debug!("Interaction received");
                // Handle interaction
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
