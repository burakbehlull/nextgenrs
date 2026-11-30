//! Discord permission flags

use serde::{Deserialize, Serialize};

/// Permission bitflags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Permission(u64);

impl Permission {
    /// Create guild invites
    pub const CREATE_INSTANT_INVITE: Self = Self(1 << 0);
    /// Kick members
    pub const KICK_MEMBERS: Self = Self(1 << 1);
    /// Ban members
    pub const BAN_MEMBERS: Self = Self(1 << 2);
    /// Administrator (all permissions)
    pub const ADMINISTRATOR: Self = Self(1 << 3);
    /// Manage channels
    pub const MANAGE_CHANNELS: Self = Self(1 << 4);
    /// Manage guild
    pub const MANAGE_GUILD: Self = Self(1 << 5);
    /// Add reactions
    pub const ADD_REACTIONS: Self = Self(1 << 6);
    /// View audit log
    pub const VIEW_AUDIT_LOG: Self = Self(1 << 7);
    /// Priority speaker
    pub const PRIORITY_SPEAKER: Self = Self(1 << 8);
    /// Stream
    pub const STREAM: Self = Self(1 << 9);
    /// View channel
    pub const VIEW_CHANNEL: Self = Self(1 << 10);
    /// Send messages
    pub const SEND_MESSAGES: Self = Self(1 << 11);
    /// Send TTS messages
    pub const SEND_TTS_MESSAGES: Self = Self(1 << 12);
    /// Manage messages
    pub const MANAGE_MESSAGES: Self = Self(1 << 13);
    /// Embed links
    pub const EMBED_LINKS: Self = Self(1 << 14);
    /// Attach files
    pub const ATTACH_FILES: Self = Self(1 << 15);
    /// Read message history
    pub const READ_MESSAGE_HISTORY: Self = Self(1 << 16);
    /// Mention everyone
    pub const MENTION_EVERYONE: Self = Self(1 << 17);
    /// Use external emojis
    pub const USE_EXTERNAL_EMOJIS: Self = Self(1 << 18);
    /// View guild insights
    pub const VIEW_GUILD_INSIGHTS: Self = Self(1 << 19);
    /// Connect to voice
    pub const CONNECT: Self = Self(1 << 20);
    /// Speak in voice
    pub const SPEAK: Self = Self(1 << 21);
    /// Mute members
    pub const MUTE_MEMBERS: Self = Self(1 << 22);
    /// Deafen members
    pub const DEAFEN_MEMBERS: Self = Self(1 << 23);
    /// Move members
    pub const MOVE_MEMBERS: Self = Self(1 << 24);
    /// Use voice activity
    pub const USE_VAD: Self = Self(1 << 25);
    /// Change nickname
    pub const CHANGE_NICKNAME: Self = Self(1 << 26);
    /// Manage nicknames
    pub const MANAGE_NICKNAMES: Self = Self(1 << 27);
    /// Manage roles
    pub const MANAGE_ROLES: Self = Self(1 << 28);
    /// Manage webhooks
    pub const MANAGE_WEBHOOKS: Self = Self(1 << 29);
    /// Manage emojis and stickers
    pub const MANAGE_EMOJIS_AND_STICKERS: Self = Self(1 << 30);
    /// Use application commands
    pub const USE_APPLICATION_COMMANDS: Self = Self(1 << 31);
    /// Request to speak
    pub const REQUEST_TO_SPEAK: Self = Self(1 << 32);
    /// Manage events
    pub const MANAGE_EVENTS: Self = Self(1 << 33);
    /// Manage threads
    pub const MANAGE_THREADS: Self = Self(1 << 34);
    /// Create public threads
    pub const CREATE_PUBLIC_THREADS: Self = Self(1 << 35);
    /// Create private threads
    pub const CREATE_PRIVATE_THREADS: Self = Self(1 << 36);
    /// Use external stickers
    pub const USE_EXTERNAL_STICKERS: Self = Self(1 << 37);
    /// Send messages in threads
    pub const SEND_MESSAGES_IN_THREADS: Self = Self(1 << 38);
    /// Use embedded activities
    pub const USE_EMBEDDED_ACTIVITIES: Self = Self(1 << 39);
    /// Moderate members (timeout)
    pub const MODERATE_MEMBERS: Self = Self(1 << 40);

    /// No permissions
    pub const NONE: Self = Self(0);

    /// Create from raw bits
    pub const fn from_bits(bits: u64) -> Self {
        Self(bits)
    }

    /// Get raw bits
    pub const fn bits(&self) -> u64 {
        self.0
    }

    /// Check if contains permission
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Add permission
    pub const fn add(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Remove permission
    pub const fn remove(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Parse from permission string
    pub fn from_string(s: &str) -> Option<Self> {
        match s {
            "CREATE_INSTANT_INVITE" => Some(Self::CREATE_INSTANT_INVITE),
            "KICK_MEMBERS" => Some(Self::KICK_MEMBERS),
            "BAN_MEMBERS" => Some(Self::BAN_MEMBERS),
            "ADMINISTRATOR" => Some(Self::ADMINISTRATOR),
            "MANAGE_CHANNELS" => Some(Self::MANAGE_CHANNELS),
            "MANAGE_GUILD" => Some(Self::MANAGE_GUILD),
            "MANAGE_MESSAGES" => Some(Self::MANAGE_MESSAGES),
            "MANAGE_ROLES" => Some(Self::MANAGE_ROLES),
            "MANAGE_WEBHOOKS" => Some(Self::MANAGE_WEBHOOKS),
            "SEND_MESSAGES" => Some(Self::SEND_MESSAGES),
            "VIEW_CHANNEL" => Some(Self::VIEW_CHANNEL),
            _ => None,
        }
    }
}

impl std::ops::BitOr for Permission {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Permission {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl std::ops::BitAnd for Permission {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl From<u64> for Permission {
    fn from(bits: u64) -> Self {
        Self(bits)
    }
}

impl From<Permission> for u64 {
    fn from(perm: Permission) -> Self {
        perm.0
    }
}
