//! Context wrapper for unified command handling

use crate::error::Result;
use crate::structures::{Channel, Guild, Interaction, Message, User};

/// Unified context for commands and interactions
#[derive(Debug, Clone)]
pub struct Context {
    /// User who triggered this context
    pub user: User,
    /// Guild (if applicable)
    pub guild: Option<Guild>,
    /// Channel
    pub channel: Option<Channel>,
    /// Whether this is an interaction
    pub is_interaction: bool,
    /// Source message (if prefix command)
    message: Option<Message>,
    /// Source interaction (if slash/button/modal)
    interaction: Option<Interaction>,
    /// Command arguments (for prefix commands)
    pub args: Vec<String>,
}

impl Context {
    /// Create a new Context from a message
    pub fn from_message(message: Message, args: Vec<String>) -> Self {
        Self {
            user: message.author.clone(),
            guild: None,
            channel: None,
            is_interaction: false,
            message: Some(message),
            interaction: None,
            args,
        }
    }

    /// Create a new Context from an interaction
    pub fn from_interaction(interaction: Interaction) -> Self {
        Self {
            user: interaction.user.clone(),
            guild: None,
            channel: None,
            is_interaction: true,
            message: None,
            interaction: Some(interaction),
            args: Vec::new(),
        }
    }

    /// Reply to the context (message or interaction)
    pub async fn reply(&self, content: impl Into<String>) -> Result<()> {
        if let Some(interaction) = &self.interaction {
            interaction.reply(content).await
        } else if let Some(message) = &self.message {
            message.reply(content).await
        } else {
            Ok(())
        }
    }

    /// Defer the reply (interactions only)
    pub async fn defer_reply(&self, ephemeral: bool) -> Result<()> {
        if let Some(interaction) = &self.interaction {
            interaction.defer_reply(ephemeral).await
        } else {
            Err(crate::error::Error::Context(
                "defer_reply can only be used with interactions".to_string(),
            ))
        }
    }

    /// Edit the reply (interactions only)
    pub async fn edit_reply(&self, content: impl Into<String>) -> Result<()> {
        if let Some(interaction) = &self.interaction {
            interaction.edit_reply(content).await
        } else {
            Err(crate::error::Error::Context(
                "edit_reply can only be used with interactions".to_string(),
            ))
        }
    }

    /// Follow up with a new message
    pub async fn follow_up(&self, content: impl Into<String>) -> Result<()> {
        if let Some(interaction) = &self.interaction {
            interaction.follow_up(content).await
        } else if let Some(message) = &self.message {
            message.reply(content).await
        } else {
            Ok(())
        }
    }

    /// Get the message (if this is a prefix command)
    pub fn message(&self) -> Option<&Message> {
        self.message.as_ref()
    }

    /// Get the interaction (if this is a slash/button/modal)
    pub fn interaction(&self) -> Option<&Interaction> {
        self.interaction.as_ref()
    }

    /// Get the command name
    pub fn command_name(&self) -> Option<&str> {
        if let Some(interaction) = &self.interaction {
            interaction.command_name.as_deref()
        } else {
            None
        }
    }

    /// Get the custom ID (for buttons, modals, selects)
    pub fn custom_id(&self) -> Option<&str> {
        self.interaction.as_ref()?.custom_id.as_deref()
    }

    /// Check if this is a command (prefix or slash)
    pub fn is_command(&self) -> bool {
        self.interaction.as_ref().map_or(false, |i| i.is_command()) || self.message.is_some()
    }

    /// Check if this is a slash command
    pub fn is_slash_command(&self) -> bool {
        self.interaction.as_ref().map_or(false, |i| i.is_command())
    }

    /// Check if this is a button interaction
    pub fn is_button(&self) -> bool {
        self.interaction.as_ref().map_or(false, |i| i.is_button())
    }

    /// Check if this is a modal submit
    pub fn is_modal_submit(&self) -> bool {
        self.interaction
            .as_ref()
            .map_or(false, |i| i.is_modal_submit())
    }

    /// Check if user has premium (SKU)
    pub fn has_premium(&self, sku_id: &str) -> bool {
        self.interaction
            .as_ref()
            .map_or(false, |i| i.has_premium(sku_id))
    }

    /// Get entitlements
    pub fn entitlements(&self) -> Vec<&crate::structures::interaction::Entitlement> {
        self.interaction
            .as_ref()
            .map(|i| i.entitlements.iter().collect())
            .unwrap_or_default()
    }

    /// Get created timestamp
    pub fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        if let Some(message) = &self.message {
            message.created_at()
        } else {
            // For interactions, we could calculate from snowflake ID
            None
        }
    }
}
