//! Channel structure

use crate::error::Result;
use crate::rest::RestClient;
use crate::types::raw::RawChannel;
use std::sync::Arc;

/// Represents a Discord channel
#[derive(Debug, Clone)]
pub struct Channel {
    /// Channel ID
    pub id: String,
    /// Channel type (0 = Text, 2 = Voice, etc.)
    pub channel_type: u8,
    /// Guild ID (if in a guild)
    pub guild_id: Option<String>,
    /// Channel name
    pub name: Option<String>,
    /// Channel topic
    pub topic: Option<String>,
    /// Whether the channel is NSFW
    pub nsfw: bool,
    /// Position in the channel list
    pub position: Option<u32>,
    /// Parent category ID
    pub parent_id: Option<String>,
    /// REST client
    rest: Option<Arc<RestClient>>,
}

impl Channel {
    /// Create from raw channel data
    pub fn from_raw(raw: RawChannel, rest: Arc<RestClient>) -> Self {
        Self {
            id: raw.id,
            channel_type: raw.channel_type,
            guild_id: raw.guild_id,
            name: raw.name,
            topic: raw.topic,
            nsfw: raw.nsfw.unwrap_or(false),
            position: raw.position,
            parent_id: raw.parent_id,
            rest: Some(rest),
        }
    }

    /// Create a simple channel (for testing)
    pub fn new(id: String, channel_type: u8) -> Self {
        Self {
            id,
            channel_type,
            guild_id: None,
            name: None,
            topic: None,
            nsfw: false,
            position: None,
            parent_id: None,
            rest: None,
        }
    }

    /// Send a message to this channel
    pub async fn send(&self, content: impl Into<String>) -> Result<()> {
        if let Some(rest) = &self.rest {
            let payload = serde_json::json!({
                "content": content.into()
            });

            rest.request_no_response(
                reqwest::Method::POST,
                &format!("/channels/{}/messages", self.id),
                Some(payload),
            )
            .await?;
        }
        Ok(())
    }

    /// Check if this is a text channel
    pub fn is_text(&self) -> bool {
        matches!(self.channel_type, 0 | 5 | 11 | 12)
    }

    /// Check if this is a voice channel
    pub fn is_voice(&self) -> bool {
        matches!(self.channel_type, 2 | 13)
    }

    /// Check if this is a DM channel
    pub fn is_dm(&self) -> bool {
        self.channel_type == 1
    }

    /// Check if this is a category
    pub fn is_category(&self) -> bool {
        self.channel_type == 4
    }
}
