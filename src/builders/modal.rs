//! Modal builder

use serde::{Deserialize, Serialize};

/// Modal builder
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalBuilder {
    custom_id: String,
    title: String,
    components: Vec<ModalComponent>,
}

/// Modal component (text input)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModalComponent {
    #[serde(rename = "type")]
    component_type: u8, // 1 = Action Row
    components: Vec<TextInput>,
}

/// Text input component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextInput {
    #[serde(rename = "type")]
    component_type: u8, // 4 = Text Input
    custom_id: String,
    label: String,
    style: u8, // 1 = Short, 2 = Paragraph
    #[serde(skip_serializing_if = "Option::is_none")]
    min_length: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_length: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    required: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    placeholder: Option<String>,
}

impl ModalBuilder {
    /// Create a new modal builder
    pub fn new(custom_id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            title: title.into(),
            components: Vec::new(),
        }
    }

    /// Add a short text input
    pub fn add_text_input(
        mut self,
        custom_id: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        let text_input = TextInput {
            component_type: 4,
            custom_id: custom_id.into(),
            label: label.into(),
            style: 1, // Short
            min_length: None,
            max_length: None,
            required: Some(true),
            value: None,
            placeholder: None,
        };

        self.components.push(ModalComponent {
            component_type: 1, // Action Row
            components: vec![text_input],
        });

        self
    }

    /// Add a paragraph text input
    pub fn add_paragraph(
        mut self,
        custom_id: impl Into<String>,
        label: impl Into<String>,
    ) -> Self {
        let text_input = TextInput {
            component_type: 4,
            custom_id: custom_id.into(),
            label: label.into(),
            style: 2, // Paragraph
            min_length: None,
            max_length: None,
            required: Some(true),
            value: None,
            placeholder: None,
        };

        self.components.push(ModalComponent {
            component_type: 1, // Action Row
            components: vec![text_input],
        });

        self
    }

    /// Add a custom text input with more options
    pub fn add_custom_text_input(mut self, text_input: TextInputBuilder) -> Self {
        self.components.push(ModalComponent {
            component_type: 1,
            components: vec![text_input.build()],
        });
        self
    }

    /// Build the modal
    pub fn build(self) -> serde_json::Value {
        serde_json::json!({
            "custom_id": self.custom_id,
            "title": self.title,
            "components": self.components
        })
    }

    /// Get custom ID
    pub fn custom_id(&self) -> &str {
        &self.custom_id
    }

    /// Get title
    pub fn title(&self) -> &str {
        &self.title
    }
}

/// Text input builder with more options
#[derive(Debug, Clone)]
pub struct TextInputBuilder {
    custom_id: String,
    label: String,
    style: u8,
    min_length: Option<u32>,
    max_length: Option<u32>,
    required: bool,
    value: Option<String>,
    placeholder: Option<String>,
}

impl TextInputBuilder {
    /// Create a short text input
    pub fn short(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            label: label.into(),
            style: 1,
            min_length: None,
            max_length: None,
            required: true,
            value: None,
            placeholder: None,
        }
    }

    /// Create a paragraph text input
    pub fn paragraph(custom_id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            custom_id: custom_id.into(),
            label: label.into(),
            style: 2,
            min_length: None,
            max_length: None,
            required: true,
            value: None,
            placeholder: None,
        }
    }

    /// Set minimum length
    pub fn min_length(mut self, min: u32) -> Self {
        self.min_length = Some(min);
        self
    }

    /// Set maximum length
    pub fn max_length(mut self, max: u32) -> Self {
        self.max_length = Some(max);
        self
    }

    /// Set if required
    pub fn required(mut self, required: bool) -> Self {
        self.required = required;
        self
    }

    /// Set default value
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Set placeholder
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Build the text input
    pub fn build(self) -> TextInput {
        TextInput {
            component_type: 4,
            custom_id: self.custom_id,
            label: self.label,
            style: self.style,
            min_length: self.min_length,
            max_length: self.max_length,
            required: Some(self.required),
            value: self.value,
            placeholder: self.placeholder,
        }
    }
}
