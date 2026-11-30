# nextgenrs

[![Crates.io](https://img.shields.io/crates/v/nextgenrs.svg)](https://crates.io/crates/nextgenrs)
[![Documentation](https://docs.rs/nextgenrs/badge.svg)](https://docs.rs/nextgenrs)
[![License](https://img.shields.io/crates/l/nextgenrs.svg)](https://github.com/burakbehlull/nextgenrs)

🦀 A simple and powerful Discord bot framework for Rust - Rust port of [discordjs-nextgen](https://github.com/burakbehlull/discordjs-nextgen).

## ✨ Features

- 🚀 **Fast and efficient** - Built on Tokio for high performance
- 🔒 **Type-safe** - Compile-time error checking
- 🎯 **Easy to use** - Intuitive API with fluent builder pattern
- 📦 **Modular** - Plugin system for extensibility
- 🎨 **Flexible** - Support for slash, prefix, and hybrid commands
- 🔌 **Rich** - Buttons, modals, select menus, and more

## 📦 Installation

Add this to your `Cargo.toml`:

```toml
[dependencies]
nextgenrs = "0.1"
tokio = { version = "1", features = ["full"] }
```

## 🚀 Quick Start

```rust
use nextgenrs::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    Logger::init();
    
    // Create app
    let mut app = App::new()
        .intents(Intents::all());
    
    // Run bot
    app.run(std::env::var("DISCORD_TOKEN")?).await?;
    
    Ok(())
}
```

## 📖 Examples

### Basic Bot

```rust
use nextgenrs::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    Logger::init();
    
    let token = std::env::var("DISCORD_TOKEN")?;
    
    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT);
    
    tracing::info!("🦀 Starting nextgenrs bot...");
    
    app.run(&token).await?;
    
    Ok(())
}
```

### With Custom Intents

```rust
use nextgenrs::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    Logger::init();
    
    let token = std::env::var("DISCORD_TOKEN")?;
    
    // Specific intents
    let intents = Intents::GUILDS 
        | Intents::GUILD_MESSAGES 
        | Intents::MESSAGE_CONTENT
        | Intents::GUILD_VOICE_STATES;
    
    let mut app = App::new().intents(intents);
    
    app.run(&token).await?;
    
    Ok(())
}
```

## 🔌 Features

Enable optional features in your `Cargo.toml`:

```toml
[dependencies]
nextgenrs = { version = "0.1", features = ["full"] }

# Or individually:
nextgenrs = { version = "0.1", features = ["cache"] }
```

Available features:
- `cache` - Caching layer for guilds, channels, users
- `voice` - Voice channel support (future)
- `full` - All features enabled

## 🏗️ Architecture

nextgenrs is designed to be modular and extensible:

- **Gateway** - WebSocket connection to Discord
- **REST** - HTTP client for Discord API
- **Structures** - Type-safe Discord entities (User, Guild, Channel, etc.)
- **Builders** - Fluent builders for commands, embeds, buttons
- **Handlers** - Command and interaction handlers
- **Context** - Unified context for messages and interactions

## 📚 Documentation

Full documentation is available at [docs.rs/nextgenrs](https://docs.rs/nextgenrs)

## 🤝 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## 📄 License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.

## 🌟 Inspiration

This project is a Rust port of [discordjs-nextgen](https://github.com/burakbehlull/discordjs-nextgen), a TypeScript Discord bot framework.

## 🔗 Links

- [Documentation](https://docs.rs/nextgenrs)
- [Crates.io](https://crates.io/crates/nextgenrs)
- [GitHub](https://github.com/burakbehlull/nextgenrs)
- [Original TypeScript Version](https://github.com/burakbehlull/discordjs-nextgen)

## ⚠️ Status

This project is in early development (v0.1.0). API may change between versions.

Current MVP features:
- ✅ Gateway connection
- ✅ REST API client
- ✅ Basic structures (User, Guild, Channel, Message)
- ✅ Intents and permissions
- ✅ Event system
- 🚧 Slash commands (in progress)
- 🚧 Prefix commands (planned)
- 🚧 Hybrid commands (planned)
- 🚧 Buttons and modals (planned)

---

Made with 🦀 and ❤️ by Burak
