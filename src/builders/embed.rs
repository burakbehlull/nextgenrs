//! Embed builder

use serde::{Deserialize, Serialize};

/// Embed builder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbedBuilder {
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    color: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    footer: Option<EmbedFooter>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct EmbedFooter {
    text: String,
}

impl EmbedBuilder {
    /// Create a new embed builder
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            color: None,
            footer: None,
        }
    }

    /// Set the title
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Set the description
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set the color
    pub fn color(mut self, color: u32) -> Self {
        self.color = Some(color);
        self
    }

    /// Set the footer
    pub fn footer(mut self, text: impl Into<String>) -> Self {
        self.footer = Some(EmbedFooter { text: text.into() });
        self
    }
}

impl Default for EmbedBuilder {
    fn default() -> Self {
        Self::new()
    }
}
