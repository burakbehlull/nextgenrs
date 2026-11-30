//! Raw Discord API structures

use serde::{Deserialize, Serialize};

/// Raw user data from Discord API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawUser {
    pub id: String,
    pub username: String,
    pub discriminator: String,
    pub avatar: Option<String>,
    pub bot: Option<bool>,
    pub system: Option<bool>,
    pub banner: Option<String>,
    pub accent_color: Option<u32>,
}

/// Raw guild data from Discord API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawGuild {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub owner_id: String,
    pub region: Option<String>,
    pub afk_channel_id: Option<String>,
    pub afk_timeout: Option<u32>,
    pub verification_level: Option<u8>,
    pub default_message_notifications: Option<u8>,
    pub explicit_content_filter: Option<u8>,
    pub roles: Option<Vec<RawRole>>,
    pub emojis: Option<Vec<RawEmoji>>,
    pub features: Option<Vec<String>>,
    pub mfa_level: Option<u8>,
    pub system_channel_id: Option<String>,
    pub member_count: Option<u32>,
    pub channels: Option<Vec<RawChannel>>,
}

/// Raw channel data from Discord API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawChannel {
    pub id: String,
    #[serde(rename = "type")]
    pub channel_type: u8,
    pub guild_id: Option<String>,
    pub position: Option<u32>,
    pub name: Option<String>,
    pub topic: Option<String>,
    pub nsfw: Option<bool>,
    pub last_message_id: Option<String>,
    pub bitrate: Option<u32>,
    pub user_limit: Option<u32>,
    pub rate_limit_per_user: Option<u32>,
    pub recipients: Option<Vec<RawUser>>,
    pub icon: Option<String>,
    pub owner_id: Option<String>,
    pub application_id: Option<String>,
    pub parent_id: Option<String>,
}

/// Raw message data from Discord API
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawMessage {
    pub id: String,
    pub channel_id: String,
    pub guild_id: Option<String>,
    pub author: RawUser,
    pub content: String,
    pub timestamp: String,
    pub edited_timestamp: Option<String>,
    pub tts: bool,
    pub mention_everyone: bool,
    pub mentions: Vec<RawUser>,
    pub mention_roles: Vec<String>,
    pub attachments: Vec<RawAttachment>,
    pub embeds: Vec<RawEmbed>,
    pub reactions: Option<Vec<RawReaction>>,
    #[serde(rename = "type")]
    pub message_type: u8,
    pub member: Option<RawMember>,
    pub referenced_message: Option<Box<RawMessage>>,
}

/// Raw attachment data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawAttachment {
    pub id: String,
    pub filename: String,
    pub size: u64,
    pub url: String,
    pub proxy_url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

/// Raw embed data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbed {
    pub title: Option<String>,
    pub description: Option<String>,
    pub url: Option<String>,
    pub timestamp: Option<String>,
    pub color: Option<u32>,
    pub footer: Option<RawEmbedFooter>,
    pub image: Option<RawEmbedImage>,
    pub thumbnail: Option<RawEmbedThumbnail>,
    pub author: Option<RawEmbedAuthor>,
    pub fields: Option<Vec<RawEmbedField>>,
}

/// Raw embed footer
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbedFooter {
    pub text: String,
    pub icon_url: Option<String>,
}

/// Raw embed image
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbedImage {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

/// Raw embed thumbnail
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbedThumbnail {
    pub url: String,
    pub height: Option<u32>,
    pub width: Option<u32>,
}

/// Raw embed author
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbedAuthor {
    pub name: String,
    pub url: Option<String>,
    pub icon_url: Option<String>,
}

/// Raw embed field
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmbedField {
    pub name: String,
    pub value: String,
    pub inline: Option<bool>,
}

/// Raw reaction data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawReaction {
    pub count: u32,
    pub me: bool,
    pub emoji: RawEmoji,
}

/// Raw emoji data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEmoji {
    pub id: Option<String>,
    pub name: String,
    pub animated: Option<bool>,
}

/// Raw role data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawRole {
    pub id: String,
    pub name: String,
    pub color: u32,
    pub hoist: bool,
    pub position: i32,
    pub permissions: String,
    pub managed: bool,
    pub mentionable: bool,
}

/// Raw member data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawMember {
    pub user: Option<RawUser>,
    pub nick: Option<String>,
    pub roles: Vec<String>,
    pub joined_at: String,
    pub premium_since: Option<String>,
    pub deaf: Option<bool>,
    pub mute: Option<bool>,
    pub permissions: Option<String>,
}

/// Raw interaction data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawInteraction {
    pub id: String,
    pub application_id: String,
    #[serde(rename = "type")]
    pub interaction_type: u8,
    pub data: Option<serde_json::Value>,
    pub guild_id: Option<String>,
    pub channel_id: Option<String>,
    pub member: Option<RawMember>,
    pub user: Option<RawUser>,
    pub token: String,
    pub version: u8,
    pub message: Option<RawMessage>,
    pub app_permissions: Option<String>,
    pub locale: Option<String>,
    pub guild_locale: Option<String>,
    pub entitlements: Option<Vec<RawEntitlement>>,
}

/// Raw entitlement data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RawEntitlement {
    pub id: String,
    pub sku_id: String,
    pub application_id: String,
    pub user_id: Option<String>,
    pub guild_id: Option<String>,
    #[serde(rename = "type")]
    pub entitlement_type: u8,
    pub deleted: Option<bool>,
    pub starts_at: Option<String>,
    pub ends_at: Option<String>,
}

/// Presence data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PresenceData {
    pub status: String,
    pub activities: Vec<ActivityData>,
    pub afk: bool,
    pub since: Option<u64>,
}

/// Activity data
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ActivityData {
    pub name: String,
    #[serde(rename = "type")]
    pub activity_type: u8,
    pub url: Option<String>,
}
