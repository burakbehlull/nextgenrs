//! Select menu builder

use serde::{Deserialize, Serialize};

/// Select menu builder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectMenuBuilder {
    #[serde(rename = "type")]
    component_type: u8, // 3 = String Select, 5 = User Select, 6 = Role Select, etc.
    custom_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<Vec<SelectOption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    min_values: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_values: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disabled: Option<bool>,
}

/// Select menu option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    label: String,
    value: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    emoji: Option<SelectEmoji>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default: Option<bool>,
}

/// Emoji for select option
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectEmoji {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    animated: Option<bool>,
}

impl SelectMenuBuilder {
    /// Create a new string select menu
    pub fn new(custom_id: impl Into<String>) -> Self {
        Self {
            component_type: 3, // String Select
            custom_id: custom_id.into(),
            options: Some(Vec::new()),
            placeholder: None,
            min_values: None,
            max_values: None,
            disabled: None,
        }
    }

    /// Create a user select menu
    pub fn user_select(custom_id: impl Into<String>) -> Self {
        Self {
            component_type: 5, // User Select
            custom_id: custom_id.into(),
            options: None,
            placeholder: None,
            min_values: None,
            max_values: None,
            disabled: None,
        }
    }

    /// Create a role select menu
    pub fn role_select(custom_id: impl Into<String>) -> Self {
        Self {
            component_type: 6, // Role Select
            custom_id: custom_id.into(),
            options: None,
            placeholder: None,
            min_values: None,
            max_values: None,
            disabled: None,
        }
    }

    /// Create a channel select menu
    pub fn channel_select(custom_id: impl Into<String>) -> Self {
        Self {
            component_type: 8, // Channel Select
            custom_id: custom_id.into(),
            options: None,
            placeholder: None,
            min_values: None,
            max_values: None,
            disabled: None,
        }
    }

    /// Add an option (for string select)
    pub fn add_option(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        if let Some(ref mut options) = self.options {
            options.push(SelectOption {
                label: label.into(),
                value: value.into(),
                description: None,
                emoji: None,
                default: None,
            });
        }
        self
    }

    /// Add an option with description
    pub fn add_option_with_description(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        if let Some(ref mut options) = self.options {
            options.push(SelectOption {
                label: label.into(),
                value: value.into(),
                description: Some(description.into()),
                emoji: None,
                default: None,
            });
        }
        self
    }

    /// Add an option with emoji
    pub fn add_option_with_emoji(
        mut self,
        label: impl Into<String>,
        value: impl Into<String>,
        emoji: impl Into<String>,
    ) -> Self {
        if let Some(ref mut options) = self.options {
            options.push(SelectOption {
                label: label.into(),
                value: value.into(),
                description: None,
                emoji: Some(SelectEmoji {
                    id: None,
                    name: Some(emoji.into()),
                    animated: None,
                }),
                default: None,
            });
        }
        self
    }

    /// Add a custom option
    pub fn add_custom_option(mut self, option: SelectOption) -> Self {
        if let Some(ref mut options) = self.options {
            options.push(option);
        }
        self
    }

    /// Set placeholder text
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Set minimum values that can be selected
    pub fn min_values(mut self, min: u32) -> Self {
        self.min_values = Some(min);
        self
    }

    /// Set maximum values that can be selected
    pub fn max_values(mut self, max: u32) -> Self {
        self.max_values = Some(max);
        self
    }

    /// Set if disabled
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    /// Get custom ID
    pub fn custom_id(&self) -> &str {
        &self.custom_id
    }
}

impl SelectOption {
    /// Create a new select option
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            description: None,
            emoji: None,
            default: None,
        }
    }

    /// Set description
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Set emoji
    pub fn emoji(mut self, emoji: impl Into<String>) -> Self {
        self.emoji = Some(SelectEmoji {
            id: None,
            name: Some(emoji.into()),
            animated: None,
        });
        self
    }

    /// Set as default
    pub fn default(mut self, default: bool) -> Self {
        self.default = Some(default);
        self
    }
}
