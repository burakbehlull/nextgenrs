//! Gateway intents

use serde::{Deserialize, Serialize};

/// Gateway intents bitflags
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Intents(u32);

impl Intents {
    /// Guild events
    pub const GUILDS: Self = Self(1 << 0);
    /// Guild member events
    pub const GUILD_MEMBERS: Self = Self(1 << 1);
    /// Guild ban events
    pub const GUILD_BANS: Self = Self(1 << 2);
    /// Guild emoji and sticker events
    pub const GUILD_EMOJIS: Self = Self(1 << 3);
    /// Guild integration events
    pub const GUILD_INTEGRATIONS: Self = Self(1 << 4);
    /// Guild webhook events
    pub const GUILD_WEBHOOKS: Self = Self(1 << 5);
    /// Guild invite events
    pub const GUILD_INVITES: Self = Self(1 << 6);
    /// Guild voice state events
    pub const GUILD_VOICE_STATES: Self = Self(1 << 7);
    /// Guild presence events
    pub const GUILD_PRESENCES: Self = Self(1 << 8);
    /// Guild message events
    pub const GUILD_MESSAGES: Self = Self(1 << 9);
    /// Guild message reaction events
    pub const GUILD_MESSAGE_REACTIONS: Self = Self(1 << 10);
    /// Guild message typing events
    pub const GUILD_MESSAGE_TYPING: Self = Self(1 << 11);
    /// Direct message events
    pub const DIRECT_MESSAGES: Self = Self(1 << 12);
    /// Direct message reaction events
    pub const DIRECT_MESSAGE_REACTIONS: Self = Self(1 << 13);
    /// Direct message typing events
    pub const DIRECT_MESSAGE_TYPING: Self = Self(1 << 14);
    /// Message content (privileged)
    pub const MESSAGE_CONTENT: Self = Self(1 << 15);

    /// All intents
    pub const ALL: Self = Self(0b1111111111111111);

    /// No intents
    pub const NONE: Self = Self(0);

    /// Create a new Intents from raw value
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// Get the raw value
    pub const fn bits(&self) -> u32 {
        self.0
    }

    /// Check if this intents contains all of the given intents
    pub const fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    /// Add an intent
    pub const fn add(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Remove an intent
    pub const fn remove(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    /// Create intents from an array of intents
    pub fn from_array(intents: &[Self]) -> Self {
        intents.iter().fold(Self::NONE, |acc, &i| acc.add(i))
    }
}

impl std::ops::BitOr for Intents {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

impl std::ops::BitOrAssign for Intents {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0;
    }
}

impl std::ops::BitAnd for Intents {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self(self.0 & rhs.0)
    }
}

impl From<u32> for Intents {
    fn from(bits: u32) -> Self {
        Self(bits)
    }
}

impl From<Intents> for u32 {
    fn from(intents: Intents) -> Self {
        intents.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_intents() {
        let intents = Intents::GUILDS | Intents::GUILD_MESSAGES;
        assert!(intents.contains(Intents::GUILDS));
        assert!(intents.contains(Intents::GUILD_MESSAGES));
        assert!(!intents.contains(Intents::DIRECT_MESSAGES));
    }

    #[test]
    fn test_all_intents() {
        let all = Intents::ALL;
        assert!(all.contains(Intents::GUILDS));
        assert!(all.contains(Intents::MESSAGE_CONTENT));
    }
}
