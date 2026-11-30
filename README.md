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

## 📖 Examples

### Slash Command

```rust
use nextgenrs::prelude::*;

struct PingCommand;

#[async_trait::async_trait]
impl SlashCommand for PingCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("ping")
            .description("Check bot latency")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🏓 Pong!").await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new()
        .intents(Intents::GUILDS)
        .command(PingCommand);
    
    app.run(std::env::var("DISCORD_TOKEN")?).await?;
    Ok(())
}
```

### Prefix Command

```rust
struct HelloCommand;

#[async_trait::async_trait]
impl PrefixCommand for HelloCommand {
    fn name(&self) -> &str { "hello" }
    
    fn aliases(&self) -> Vec<&str> {
        vec!["hi", "hey"]
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        let name = args.first().map(|s| s.as_str()).unwrap_or("World");
        ctx.reply(format!("👋 Hello, {}!", name)).await?;
        Ok(())
    }
}

let mut app = App::new()
    .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
    .prefix("!")
    .prefix_command(HelloCommand);
```

### Hybrid Command (Works as both slash and prefix)

```rust
struct InfoCommand;

#[async_trait::async_trait]
impl HybridCommand for InfoCommand {
    fn name(&self) -> &str { "info" }
    fn description(&self) -> &str { "Get bot info" }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply("🦀 NextGenRS Bot!").await?;
        Ok(())
    }
}

let mut app = App::new()
    .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
    .prefix("!")
    .hybrid_command(InfoCommand); // Works as !info and /info
```

### Button Handler

```rust
struct ClickButton;

#[async_trait::async_trait]
impl ButtonHandler for ClickButton {
    fn custom_id(&self) -> &str { "click_me" }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🎉 Button clicked!").await?;
        Ok(())
    }
}

let mut app = App::new()
    .intents(Intents::GUILDS)
    .button(ClickButton);
```

### Modal Handler

```rust
struct FeedbackModal;

#[async_trait::async_trait]
impl ModalHandler for FeedbackModal {
    fn custom_id(&self) -> &str { "feedback" }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("📝 Feedback received!").await?;
        Ok(())
    }
}

let mut app = App::new()
    .intents(Intents::GUILDS)
    .modal(FeedbackModal);
```

### Select Menu Handler

```rust
struct ColorSelect;

#[async_trait::async_trait]
impl SelectHandler for ColorSelect {
    fn custom_id(&self) -> &str { "color_select" }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        let color = values.first().unwrap();
        ctx.reply(format!("🎨 You selected: {}", color)).await?;
        Ok(())
    }
}

let mut app = App::new()
    .intents(Intents::GUILDS)
    .select(ColorSelect);
```

### Full Example

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .prefix("!")
        // Commands
        .command(PingCommand)
        .prefix_command(HelloCommand)
        .hybrid_command(InfoCommand)
        // Interactions
        .button(ClickButton)
        .modal(FeedbackModal)
        .select(ColorSelect);
    
    app.run(std::env::var("DISCORD_TOKEN")?).await?;
    Ok(())
}
```

See `examples/` directory for more complete examples!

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

This project is in active development (v0.1.0). The core features are now functional!

**✅ Implemented Features:**
- ✅ Gateway connection
- ✅ REST API client
- ✅ Basic structures (User, Guild, Channel, Message, Interaction)
- ✅ Intents and permissions
- ✅ Event system with handler registry
- ✅ **Slash commands** - Full support with auto-registration
- ✅ **Prefix commands** - With aliases support
- ✅ **Hybrid commands** - Works as both slash and prefix
- ✅ **Button handlers** - Interactive button components
- ✅ **Modal handlers** - Form submissions
- ✅ **Select menu handlers** - String, User, Role, Channel selects
- ✅ **Command registry system** - Easy command registration
- ✅ **Context API** - Unified interface for messages and interactions

**🚧 Coming Soon:**
- Component builders for messages (buttons, selects in messages)
- Context menu commands
- Autocomplete handlers
- Advanced caching
- Voice support

---

Made with 🦀 and ❤️ by [Burak Behlul](https://github.com/burakbehlull)

## 🚀 Getting Started

Check out:
- 📖 [Complete Usage Guide](USAGE.md)
- 💡 [Examples Directory](examples/)
- 📦 [Crates.io](https://crates.io/crates/nextgenrs)
- 📚 [API Documentation](https://docs.rs/nextgenrs)
