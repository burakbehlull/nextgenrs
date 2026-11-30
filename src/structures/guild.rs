//! Guild (Server) structure

use crate::rest::RestClient;
use crate::structures::Channel;
use crate::types::raw::RawGuild;
use std::collections::HashMap;
use std::sync::Arc;

/// Represents a Discord guild (server)
#[derive(Debug, Clone)]
pub struct Guild {
    /// Guild ID
    pub id: String,
    /// Guild name
    pub name: String,
    /// Icon hash
    pub icon: Option<String>,
    /// Owner ID
    pub owner_id: String,
    /// Member count
    pub member_count: Option<u32>,
    /// Channels in this guild
    pub channels: HashMap<String, Channel>,
    /// REST client
    #[allow(dead_code)]
    rest: Option<Arc<RestClient>>,
}

impl Guild {
    /// Create from raw guild data
    pub fn from_raw(raw: RawGuild, rest: Arc<RestClient>) -> Self {
        let channels = raw
            .channels
            .unwrap_or_default()
            .into_iter()
            .map(|ch| {
                let channel = Channel::from_raw(ch, rest.clone());
                (channel.id.clone(), channel)
            })
            .collect();

        Self {
            id: raw.id,
            name: raw.name,
            icon: raw.icon,
            owner_id: raw.owner_id,
            member_count: raw.member_count,
            channels,
            rest: Some(rest),
        }
    }

    /// Create a simple guild (for testing)
    pub fn new(id: String, name: String) -> Self {
        Self {
            id,
            name,
            icon: None,
            owner_id: String::new(),
            member_count: None,
            channels: HashMap::new(),
            rest: None,
        }
    }

    /// Get the guild icon URL
    pub fn icon_url(&self, size: Option<u16>) -> Option<String> {
        self.icon.as_ref().map(|hash| {
            let size_str = size.map(|s| format!("?size={}", s)).unwrap_or_default();
            let ext = if hash.starts_with("a_") { "gif" } else { "png" };
            format!(
                "https://cdn.discordapp.com/icons/{}/{}.{}{}",
                self.id, hash, ext, size_str
            )
        })
    }

    /// Get a channel by ID
    pub fn get_channel(&self, channel_id: &str) -> Option<&Channel> {
        self.channels.get(channel_id)
    }
}
