//! # nextgenrs
//!
//! A simple and powerful Discord bot framework for Rust.
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use nextgenrs::prelude::*;
//!
//! #[tokio::main]
//! async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
//!     let token = std::env::var("DISCORD_TOKEN")?;
//!     
//!     let mut app = App::new()
//!         .intents(Intents::ALL);
//!     
//!     app.run(&token).await?;
//!     Ok(())
//! }
//! ```
//!
//! ## Features
//!
//! - **Slash Commands** - Easy-to-use slash command builder
//! - **Prefix Commands** - Traditional prefix-based commands
//! - **Hybrid Commands** - Single command definition for both slash and prefix
//! - **Buttons & Modals** - Interactive components support
//! - **Context API** - Unified context for messages and interactions
//! - **Middleware** - Request/response middleware system
//! - **Plugin System** - Extensible architecture

#![warn(missing_docs)]
#![allow(missing_docs)] // Temporarily allow missing docs for internal types
#![warn(clippy::all)]
#![doc(html_root_url = "https://docs.rs/nextgenrs/0.1.0")]

pub mod builders;
pub mod client;
pub mod error;
pub mod gateway;
pub mod handlers;
pub mod rest;
pub mod structures;
pub mod types;
pub mod utils;

/// Commonly used types and traits
pub mod prelude {
    pub use crate::builders::{
        ButtonBuilder, EmbedBuilder, ModalBuilder, SelectMenuBuilder, SelectOption,
        SlashCommandBuilder, TextInputBuilder,
    };
    pub use crate::client::App;
    pub use crate::error::{Error, Result};
    pub use crate::gateway::Gateway;
    pub use crate::handlers::{
        ButtonHandler, HybridCommand, ModalHandler, PrefixCommand, Registry, SelectHandler,
        SlashCommand,
    };
    pub use crate::rest::RestClient;
    pub use crate::structures::{Channel, Context, Guild, Interaction, Message, User};
    pub use crate::types::{Intents, Permission};
}

// Re-exports
pub use client::App;
pub use error::{Error, Result};
pub use types::Intents;

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_exists() {
        assert!(!VERSION.is_empty());
        assert_eq!(VERSION, "0.2.0");
    }
}
