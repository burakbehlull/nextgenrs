//! Slash command builder

use serde::{Deserialize, Serialize};

/// Slash command builder
#[derive(Debug, Clone)]
pub struct SlashCommandBuilder {
    name: String,
    description: String,
    options: Vec<CommandOption>,
}

/// Command option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandOption {
    pub name: String,
    pub description: String,
    #[serde(rename = "type")]
    pub option_type: u8,
    pub required: Option<bool>,
}

impl SlashCommandBuilder {
    /// Create a new slash command builder
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            description: String::new(),
            options: Vec::new(),
        }
    }

    /// Set the command description
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// Add a string option
    pub fn add_string_option(
        mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        required: bool,
    ) -> Self {
        self.options.push(CommandOption {
            name: name.into(),
            description: description.into(),
            option_type: 3, // STRING
            required: Some(required),
        });
        self
    }

    /// Get the command name
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Get the command description
    pub fn description_text(&self) -> &str {
        &self.description
    }

    /// Build the command as JSON
    pub fn build(self) -> serde_json::Value {
        serde_json::json!({
            "name": self.name,
            "description": self.description,
            "options": self.options
        })
    }
}
