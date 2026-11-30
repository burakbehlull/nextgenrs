//! Button builder

use serde::{Deserialize, Serialize};

/// Button builder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ButtonBuilder {
    custom_id: String,
    label: String,
    style: u8,
}

impl ButtonBuilder {
    /// Create a new button builder
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            label: String::new(),
            style: 1, // Primary
        }
    }

    /// Set the button label
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    /// Set the button style
    pub fn style(mut self, style: u8) -> Self {
        self.style = style;
        self
    }
}
