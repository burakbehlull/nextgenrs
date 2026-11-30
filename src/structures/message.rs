//! Message structure

use crate::error::Result;
use crate::rest::RestClient;
use crate::structures::User;
use crate::types::raw::{RawAttachment, RawEmbed, RawMessage};
use std::sync::Arc;

/// Represents a Discord message
#[derive(Debug, Clone)]
pub struct Message {
    /// Message ID
    pub id: String,
    /// Channel ID
    pub channel_id: String,
    /// Guild ID (if in a guild)
    pub guild_id: Option<String>,
    /// Message author
    pub author: User,
    /// Message content
    pub content: String,
    /// Timestamp
    pub timestamp: String,
    /// Whether message is edited
    pub edited_timestamp: Option<String>,
    /// Message type
    pub message_type: u8,
    /// Embeds
    pub embeds: Vec<RawEmbed>,
    /// Attachments
    pub attachments: Vec<RawAttachment>,
    /// Mentions everyone
    pub mention_everyone: bool,
    /// REST client for API calls
    rest: Option<Arc<RestClient>>,
}

impl Message {
    /// Create a new Message from raw data
    pub fn from_raw(raw: RawMessage, rest: Arc<RestClient>) -> Self {
        Self {
            id: raw.id,
            channel_id: raw.channel_id,
            guild_id: raw.guild_id,
            author: User::from_raw(raw.author),
            content: raw.content,
            timestamp: raw.timestamp,
            edited_timestamp: raw.edited_timestamp,
            message_type: raw.message_type,
            embeds: raw.embeds,
            attachments: raw.attachments,
            mention_everyone: raw.mention_everyone,
            rest: Some(rest),
        }
    }

    /// Create a simple message (for testing)
    pub fn new(id: String, channel_id: String, author: User, content: String) -> Self {
        Self {
            id,
            channel_id,
            guild_id: None,
            author,
            content,
            timestamp: chrono::Utc::now().to_rfc3339(),
            edited_timestamp: None,
            message_type: 0,
            embeds: Vec::new(),
            attachments: Vec::new(),
            mention_everyone: false,
            rest: None,
        }
    }

    /// Reply to this message
    pub async fn reply(&self, content: impl Into<String>) -> Result<()> {
        if let Some(rest) = &self.rest {
            let payload = serde_json::json!({
                "content": content.into(),
                "message_reference": {
                    "message_id": self.id,
                    "channel_id": self.channel_id,
                    "guild_id": self.guild_id
                }
            });

            rest.request_no_response(
                reqwest::Method::POST,
                &format!("/channels/{}/messages", self.channel_id),
                Some(payload),
            )
            .await?;
        }
        Ok(())
    }

    /// Delete this message
    pub async fn delete(&self) -> Result<()> {
        if let Some(rest) = &self.rest {
            rest.request_no_response(
                reqwest::Method::DELETE,
                &format!("/channels/{}/messages/{}", self.channel_id, self.id),
                None::<()>,
            )
            .await?;
        }
        Ok(())
    }

    /// Get created timestamp as DateTime
    pub fn created_at(&self) -> Option<chrono::DateTime<chrono::Utc>> {
        chrono::DateTime::parse_from_rfc3339(&self.timestamp)
            .ok()
            .map(|dt| dt.with_timezone(&chrono::Utc))
    }
}
