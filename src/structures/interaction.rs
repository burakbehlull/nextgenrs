//! Interaction structure

use crate::error::Result;
use crate::rest::RestClient;
use crate::structures::User;
use crate::types::raw::{RawEntitlement, RawInteraction};
use serde_json::Value;
use std::sync::Arc;

/// Represents a Discord interaction
#[derive(Debug, Clone)]
pub struct Interaction {
    /// Interaction ID
    pub id: String,
    /// Application ID
    pub application_id: String,
    /// Interaction type (2 = Application Command, 3 = Message Component, 5 = Modal Submit)
    pub interaction_type: u8,
    /// User who triggered the interaction
    pub user: User,
    /// Interaction token (for responding)
    pub token: String,
    /// Guild ID (if in a guild)
    pub guild_id: Option<String>,
    /// Channel ID
    pub channel_id: Option<String>,
    /// Command data
    pub data: Option<Value>,
    /// Entitlements
    pub entitlements: Vec<Entitlement>,
    /// Custom ID (for buttons, modals, selects)
    pub custom_id: Option<String>,
    /// Command name (for slash commands)
    pub command_name: Option<String>,
    /// REST client
    rest: Arc<RestClient>,
}

/// Entitlement (SKU ownership)
#[derive(Debug, Clone)]
pub struct Entitlement {
    pub id: String,
    pub sku_id: String,
    pub application_id: String,
    pub user_id: Option<String>,
    pub guild_id: Option<String>,
    pub entitlement_type: u8,
    pub deleted: bool,
    pub starts_at: Option<chrono::DateTime<chrono::Utc>>,
    pub ends_at: Option<chrono::DateTime<chrono::Utc>>,
}

impl Interaction {
    /// Create from raw interaction data
    pub fn from_raw(raw: RawInteraction, rest: Arc<RestClient>) -> Self {
        let user = if let Some(member) = &raw.member {
            if let Some(user) = &member.user {
                User::from_raw(user.clone())
            } else {
                User::from_raw(raw.user.clone().unwrap_or_default())
            }
        } else {
            User::from_raw(raw.user.clone().unwrap_or_default())
        };

        let entitlements = raw
            .entitlements
            .unwrap_or_default()
            .into_iter()
            .map(|e| Entitlement::from_raw(e))
            .collect();

        let (custom_id, command_name) = if let Some(ref data) = raw.data {
            (
                data.get("custom_id")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                data.get("name").and_then(|v| v.as_str()).map(String::from),
            )
        } else {
            (None, None)
        };

        Self {
            id: raw.id,
            application_id: raw.application_id,
            interaction_type: raw.interaction_type,
            user,
            token: raw.token,
            guild_id: raw.guild_id,
            channel_id: raw.channel_id,
            data: raw.data,
            entitlements,
            custom_id,
            command_name,
            rest,
        }
    }

    /// Create a simple interaction (for testing)
    pub fn new(
        id: String,
        interaction_type: u8,
        user: User,
        token: String,
        rest: Arc<RestClient>,
    ) -> Self {
        Self {
            id,
            application_id: String::new(),
            interaction_type,
            user,
            token,
            guild_id: None,
            channel_id: None,
            data: None,
            entitlements: Vec::new(),
            custom_id: None,
            command_name: None,
            rest,
        }
    }

    /// Reply to the interaction
    pub async fn reply(&self, content: impl Into<String>) -> Result<()> {
        let payload = serde_json::json!({
            "type": 4, // CHANNEL_MESSAGE_WITH_SOURCE
            "data": {
                "content": content.into()
            }
        });

        self.rest
            .request_no_response(
                reqwest::Method::POST,
                &format!("/interactions/{}/{}/callback", self.id, self.token),
                Some(payload),
            )
            .await
    }

    /// Defer the reply (show "thinking..." state)
    pub async fn defer_reply(&self, ephemeral: bool) -> Result<()> {
        let payload = serde_json::json!({
            "type": 5, // DEFERRED_CHANNEL_MESSAGE_WITH_SOURCE
            "data": {
                "flags": if ephemeral { 64 } else { 0 }
            }
        });

        self.rest
            .request_no_response(
                reqwest::Method::POST,
                &format!("/interactions/{}/{}/callback", self.id, self.token),
                Some(payload),
            )
            .await
    }

    /// Edit the original reply
    pub async fn edit_reply(&self, content: impl Into<String>) -> Result<()> {
        let payload = serde_json::json!({
            "content": content.into()
        });

        self.rest
            .request_no_response(
                reqwest::Method::PATCH,
                &format!(
                    "/webhooks/{}/{}/messages/@original",
                    self.application_id, self.token
                ),
                Some(payload),
            )
            .await
    }

    /// Follow up with a new message
    pub async fn follow_up(&self, content: impl Into<String>) -> Result<()> {
        let payload = serde_json::json!({
            "content": content.into()
        });

        self.rest
            .request_no_response(
                reqwest::Method::POST,
                &format!("/webhooks/{}/{}", self.application_id, self.token),
                Some(payload),
            )
            .await
    }

    /// Check if this is a slash command
    pub fn is_command(&self) -> bool {
        self.interaction_type == 2
    }

    /// Check if this is a button
    pub fn is_button(&self) -> bool {
        self.interaction_type == 3 && self.custom_id.is_some()
    }

    /// Check if this is a modal submit
    pub fn is_modal_submit(&self) -> bool {
        self.interaction_type == 5
    }

    /// Check if this is an autocomplete interaction
    pub fn is_autocomplete(&self) -> bool {
        self.interaction_type == 4
    }

    /// Check if user has premium (SKU)
    pub fn has_premium(&self, sku_id: &str) -> bool {
        let now = chrono::Utc::now();
        self.entitlements
            .iter()
            .any(|e| e.sku_id == sku_id && !e.deleted && e.ends_at.map_or(true, |end| end > now))
    }
}

impl Entitlement {
    /// Create from raw entitlement data
    pub fn from_raw(raw: RawEntitlement) -> Self {
        Self {
            id: raw.id,
            sku_id: raw.sku_id,
            application_id: raw.application_id,
            user_id: raw.user_id,
            guild_id: raw.guild_id,
            entitlement_type: raw.entitlement_type,
            deleted: raw.deleted.unwrap_or(false),
            starts_at: raw
                .starts_at
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
            ends_at: raw
                .ends_at
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
                .map(|dt| dt.with_timezone(&chrono::Utc)),
        }
    }
}

impl Default for RawUser {
    fn default() -> Self {
        Self {
            id: String::from("0"),
            username: String::from("Unknown"),
            discriminator: String::from("0000"),
            avatar: None,
            bot: None,
            system: None,
            banner: None,
            accent_color: None,
        }
    }
}

use crate::types::raw::RawUser;
