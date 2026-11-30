//! Command and handler registry

use crate::error::Result;
use crate::handlers::{ButtonHandler, HybridCommand, PrefixCommand, SlashCommand};
use crate::structures::Context;
use std::collections::HashMap;
use std::sync::Arc;

/// Registry for all commands and handlers
pub struct Registry {
    /// Slash commands
    slash_commands: HashMap<String, Arc<dyn SlashCommand>>,
    /// Prefix commands
    prefix_commands: HashMap<String, Arc<dyn PrefixCommand>>,
    /// Hybrid commands
    hybrid_commands: HashMap<String, Arc<dyn HybridCommand>>,
    /// Button handlers
    button_handlers: HashMap<String, Arc<dyn ButtonHandler>>,
    /// Modal handlers
    modal_handlers: HashMap<String, Arc<dyn ModalHandler>>,
    /// Select menu handlers
    select_handlers: HashMap<String, Arc<dyn SelectHandler>>,
}

/// Modal submit handler
#[async_trait::async_trait]
pub trait ModalHandler: Send + Sync {
    /// Custom ID of the modal
    fn custom_id(&self) -> &str;

    /// Execute when modal is submitted
    async fn run(&self, ctx: &Context) -> Result<()>;
}

/// Select menu handler
#[async_trait::async_trait]
pub trait SelectHandler: Send + Sync {
    /// Custom ID of the select menu
    fn custom_id(&self) -> &str;

    /// Execute when option is selected
    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()>;
}

impl Registry {
    /// Create a new registry
    pub fn new() -> Self {
        Self {
            slash_commands: HashMap::new(),
            prefix_commands: HashMap::new(),
            hybrid_commands: HashMap::new(),
            button_handlers: HashMap::new(),
            modal_handlers: HashMap::new(),
            select_handlers: HashMap::new(),
        }
    }

    /// Register a slash command
    pub fn register_slash_command(&mut self, command: Arc<dyn SlashCommand>) {
        let name = command.data().name().to_string();
        tracing::debug!("Registering slash command: {}", name);
        self.slash_commands.insert(name, command);
    }

    /// Register a prefix command
    pub fn register_prefix_command(&mut self, command: Arc<dyn PrefixCommand>) {
        let name = command.name().to_string();
        tracing::debug!("Registering prefix command: {}", name);
        self.prefix_commands.insert(name, command);
    }

    /// Register a hybrid command
    pub fn register_hybrid_command(&mut self, command: Arc<dyn HybridCommand>) {
        let name = command.name().to_string();
        tracing::debug!("Registering hybrid command: {}", name);
        self.hybrid_commands.insert(name, command);
    }

    /// Register a button handler
    pub fn register_button_handler(&mut self, handler: Arc<dyn ButtonHandler>) {
        let custom_id = handler.custom_id().to_string();
        tracing::debug!("Registering button handler: {}", custom_id);
        self.button_handlers.insert(custom_id, handler);
    }

    /// Register a modal handler
    pub fn register_modal_handler(&mut self, handler: Arc<dyn ModalHandler>) {
        let custom_id = handler.custom_id().to_string();
        tracing::debug!("Registering modal handler: {}", custom_id);
        self.modal_handlers.insert(custom_id, handler);
    }

    /// Register a select menu handler
    pub fn register_select_handler(&mut self, handler: Arc<dyn SelectHandler>) {
        let custom_id = handler.custom_id().to_string();
        tracing::debug!("Registering select handler: {}", custom_id);
        self.select_handlers.insert(custom_id, handler);
    }

    /// Get a slash command by name
    pub fn get_slash_command(&self, name: &str) -> Option<&Arc<dyn SlashCommand>> {
        self.slash_commands.get(name).or_else(|| {
            self.hybrid_commands
                .get(name)
                .map(|_| &self.slash_commands[name])
        })
    }

    /// Get a prefix command by name
    pub fn get_prefix_command(&self, name: &str) -> Option<&Arc<dyn PrefixCommand>> {
        self.prefix_commands
            .get(name)
            .or_else(|| {
                // Check aliases
                self.prefix_commands.iter().find_map(|(_, cmd)| {
                    if cmd.aliases().contains(&name) {
                        Some(cmd)
                    } else {
                        None
                    }
                })
            })
    }

    /// Get a hybrid command by name
    pub fn get_hybrid_command(&self, name: &str) -> Option<&Arc<dyn HybridCommand>> {
        self.hybrid_commands.get(name)
    }

    /// Get a button handler by custom ID
    pub fn get_button_handler(&self, custom_id: &str) -> Option<&Arc<dyn ButtonHandler>> {
        self.button_handlers.get(custom_id)
    }

    /// Get a modal handler by custom ID
    pub fn get_modal_handler(&self, custom_id: &str) -> Option<&Arc<dyn ModalHandler>> {
        self.modal_handlers.get(custom_id)
    }

    /// Get a select handler by custom ID
    pub fn get_select_handler(&self, custom_id: &str) -> Option<&Arc<dyn SelectHandler>> {
        self.select_handlers.get(custom_id)
    }

    /// Get all slash commands (for registration with Discord)
    pub fn get_all_slash_commands(&self) -> Vec<serde_json::Value> {
        let mut commands = Vec::new();

        // Add pure slash commands
        for cmd in self.slash_commands.values() {
            commands.push(cmd.data().build());
        }

        // Add hybrid commands as slash commands
        for cmd in self.hybrid_commands.values() {
            commands.push(serde_json::json!({
                "name": cmd.name(),
                "description": cmd.description(),
            }));
        }

        commands
    }

    /// Execute a slash command
    pub async fn execute_slash_command(&self, name: &str, ctx: &Context) -> Result<()> {
        if let Some(hybrid) = self.get_hybrid_command(name) {
            hybrid.run(ctx, vec![]).await
        } else if let Some(slash) = self.get_slash_command(name) {
            slash.run(ctx).await
        } else {
            tracing::warn!("Slash command not found: {}", name);
            Ok(())
        }
    }

    /// Execute a prefix command
    pub async fn execute_prefix_command(
        &self,
        name: &str,
        ctx: &Context,
        args: Vec<String>,
    ) -> Result<()> {
        if let Some(hybrid) = self.get_hybrid_command(name) {
            hybrid.run(ctx, args).await
        } else if let Some(prefix) = self.get_prefix_command(name) {
            prefix.run(ctx, args).await
        } else {
            tracing::warn!("Prefix command not found: {}", name);
            Ok(())
        }
    }

    /// Execute a button handler
    pub async fn execute_button_handler(&self, custom_id: &str, ctx: &Context) -> Result<()> {
        if let Some(handler) = self.get_button_handler(custom_id) {
            handler.run(ctx).await
        } else {
            tracing::warn!("Button handler not found: {}", custom_id);
            Ok(())
        }
    }

    /// Execute a modal handler
    pub async fn execute_modal_handler(&self, custom_id: &str, ctx: &Context) -> Result<()> {
        if let Some(handler) = self.get_modal_handler(custom_id) {
            handler.run(ctx).await
        } else {
            tracing::warn!("Modal handler not found: {}", custom_id);
            Ok(())
        }
    }

    /// Execute a select handler
    pub async fn execute_select_handler(
        &self,
        custom_id: &str,
        ctx: &Context,
        values: Vec<String>,
    ) -> Result<()> {
        if let Some(handler) = self.get_select_handler(custom_id) {
            handler.run(ctx, values).await
        } else {
            tracing::warn!("Select handler not found: {}", custom_id);
            Ok(())
        }
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}
