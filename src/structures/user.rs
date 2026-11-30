//! User structure

use crate::types::raw::RawUser;

/// Represents a Discord user
#[derive(Debug, Clone)]
pub struct User {
    /// User ID
    pub id: String,
    /// Username
    pub username: String,
    /// Discriminator (legacy, now usually "0")
    pub discriminator: String,
    /// Avatar hash
    pub avatar: Option<String>,
    /// Whether the user is a bot
    pub bot: bool,
    /// Whether the user is a system user
    pub system: bool,
    /// Banner hash
    pub banner: Option<String>,
    /// Accent color
    pub accent_color: Option<u32>,
}

impl User {
    /// Create a User from raw data
    pub fn from_raw(raw: RawUser) -> Self {
        Self {
            id: raw.id,
            username: raw.username,
            discriminator: raw.discriminator,
            avatar: raw.avatar,
            bot: raw.bot.unwrap_or(false),
            system: raw.system.unwrap_or(false),
            banner: raw.banner,
            accent_color: raw.accent_color,
        }
    }

    /// Get the user's tag (username#discriminator)
    pub fn tag(&self) -> String {
        format!("{}#{}", self.username, self.discriminator)
    }

    /// Get the user's mention string
    pub fn mention(&self) -> String {
        format!("<@{}>", self.id)
    }

    /// Get the user's avatar URL
    pub fn avatar_url(&self, size: Option<u16>) -> Option<String> {
        self.avatar.as_ref().map(|hash| {
            let size_str = size.map(|s| format!("?size={}", s)).unwrap_or_default();
            let ext = if hash.starts_with("a_") { "gif" } else { "png" };
            format!(
                "https://cdn.discordapp.com/avatars/{}/{}.{}{}",
                self.id, hash, ext, size_str
            )
        })
    }

    /// Get the default avatar URL
    pub fn default_avatar_url(&self) -> String {
        let discriminator = self.discriminator.parse::<u32>().unwrap_or(0);
        let index = if self.discriminator == "0" {
            // New username system
            (self.id.parse::<u64>().unwrap_or(0) >> 22) % 6
        } else {
            // Legacy discriminator system
            (discriminator % 5) as u64
        };

        format!("https://cdn.discordapp.com/embed/avatars/{}.png", index)
    }

    /// Get the display avatar URL (custom or default)
    pub fn display_avatar_url(&self, size: Option<u16>) -> String {
        self.avatar_url(size)
            .unwrap_or_else(|| self.default_avatar_url())
    }
}

impl From<RawUser> for User {
    fn from(raw: RawUser) -> Self {
        Self::from_raw(raw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_user_tag() {
        let user = User {
            id: "123456789".to_string(),
            username: "TestUser".to_string(),
            discriminator: "0001".to_string(),
            avatar: None,
            bot: false,
            system: false,
            banner: None,
            accent_color: None,
        };

        assert_eq!(user.tag(), "TestUser#0001");
    }

    #[test]
    fn test_user_mention() {
        let user = User {
            id: "123456789".to_string(),
            username: "TestUser".to_string(),
            discriminator: "0".to_string(),
            avatar: None,
            bot: false,
            system: false,
            banner: None,
            accent_color: None,
        };

        assert_eq!(user.mention(), "<@123456789>");
    }
}
