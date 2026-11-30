# NextGenRS - Complete Usage Guide

## 📚 Table of Contents

1. [Installation](#installation)
2. [Quick Start](#quick-start)
3. [Slash Commands](#slash-commands)
4. [Prefix Commands](#prefix-commands)
5. [Hybrid Commands](#hybrid-commands)
6. [Button Handlers](#button-handlers)
7. [Modal Handlers](#modal-handlers)
8. [Select Menu Handlers](#select-menu-handlers)
9. [Context API](#context-api)
10. [Advanced Features](#advanced-features)

---

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
nextgenrs = "0.1"
tokio = { version = "1", features = ["full"] }
async-trait = "0.1"
```

---

## Quick Start

```rust
use nextgenrs::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger (optional but recommended)
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();
    
    // Get token from environment
    let token = std::env::var("DISCORD_TOKEN")?;
    
    // Create and configure app
    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .prefix("!"); // Set prefix for text commands
    
    // Run bot
    app.run(&token).await?;
    
    Ok(())
}
```

---

## Slash Commands

Slash commands are Discord's native command system (the `/` commands).

### Basic Slash Command

```rust
use nextgenrs::prelude::*;

struct PingCommand;

#[async_trait::async_trait]
impl SlashCommand for PingCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("ping")
            .description("Check if the bot is online")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🏓 Pong! Bot is online!").await?;
        Ok(())
    }
}

// Register in main
let mut app = App::new()
    .intents(Intents::GUILDS)
    .command(PingCommand);
```

### Deferred Reply (for slow commands)

```rust
struct SlowCommand;

#[async_trait::async_trait]
impl SlashCommand for SlowCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("slow")
            .description("A command that takes time")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        // Show "thinking..." state
        ctx.defer_reply(false).await?;
        
        // Do expensive operation
        tokio::time::sleep(tokio::time::Duration::from_secs(3)).await;
        
        // Edit the deferred reply
        ctx.edit_reply("✅ Done!").await?;
        Ok(())
    }
}
```

---

## Prefix Commands

Traditional text-based commands (e.g., `!ping`).

### Basic Prefix Command

```rust
struct HelpCommand;

#[async_trait::async_trait]
impl PrefixCommand for HelpCommand {
    fn name(&self) -> &str {
        "help"
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply("📚 Available commands: !help, !ping, !say").await?;
        Ok(())
    }
}

// Register with prefix
let mut app = App::new()
    .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
    .prefix("!") // Set prefix
    .prefix_command(HelpCommand);
```

### Command with Aliases

```rust
struct PingCommand;

#[async_trait::async_trait]
impl PrefixCommand for PingCommand {
    fn name(&self) -> &str {
        "ping"
    }
    
    // Multiple ways to trigger: !ping, !p, !pong
    fn aliases(&self) -> Vec<&str> {
        vec!["p", "pong"]
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply("🏓 Pong!").await?;
        Ok(())
    }
}
```

### Command with Arguments

```rust
struct SayCommand;

#[async_trait::async_trait]
impl PrefixCommand for SayCommand {
    fn name(&self) -> &str {
        "say"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        if args.is_empty() {
            ctx.reply("❌ Usage: !say <message>").await?;
            return Ok(());
        }
        
        let message = args.join(" ");
        ctx.reply(message).await?;
        Ok(())
    }
}

// Usage: !say Hello world!
```

---

## Hybrid Commands

Hybrid commands work as **both** slash commands AND prefix commands!

```rust
struct InfoCommand;

#[async_trait::async_trait]
impl HybridCommand for InfoCommand {
    fn name(&self) -> &str {
        "info"
    }
    
    fn description(&self) -> &str {
        "Get bot information"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        // This works for BOTH /info and !info
        ctx.reply("🦀 NextGenRS Bot v0.1.0").await?;
        Ok(())
    }
}

// Register as hybrid
let mut app = App::new()
    .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
    .prefix("!")
    .hybrid_command(InfoCommand);

// Now works as BOTH:
// - /info (slash)
// - !info (prefix)
```

---

## Button Handlers

Handle button click interactions.

```rust
struct ConfirmButton;

#[async_trait::async_trait]
impl ButtonHandler for ConfirmButton {
    fn custom_id(&self) -> &str {
        "confirm_btn"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("✅ Confirmed!").await?;
        Ok(())
    }
}

// Register
let mut app = App::new()
    .intents(Intents::GUILDS)
    .button(ConfirmButton);
```

---

## Modal Handlers

Handle form submissions.

```rust
struct FeedbackModal;

#[async_trait::async_trait]
impl ModalHandler for FeedbackModal {
    fn custom_id(&self) -> &str {
        "feedback_modal"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("📝 Thank you for your feedback!").await?;
        Ok(())
    }
}

// Register
let mut app = App::new()
    .intents(Intents::GUILDS)
    .modal(FeedbackModal);
```

---

## Select Menu Handlers

Handle dropdown menu selections.

```rust
struct ColorSelect;

#[async_trait::async_trait]
impl SelectHandler for ColorSelect {
    fn custom_id(&self) -> &str {
        "color_select"
    }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        let color = values.first().map(|s| s.as_str()).unwrap_or("none");
        ctx.reply(format!("🎨 You selected: {}", color)).await?;
        Ok(())
    }
}

// Register
let mut app = App::new()
    .intents(Intents::GUILDS)
    .select(ColorSelect);
```

---

## Context API

The `Context` provides a unified interface for both message commands and interactions.

```rust
async fn run(&self, ctx: &Context) -> Result<()> {
    // Reply to the command/interaction
    ctx.reply("Hello!").await?;
    
    // Defer reply (interactions only - shows "thinking...")
    ctx.defer_reply(false).await?;
    
    // Edit deferred reply
    ctx.edit_reply("Done!").await?;
    
    // Follow up with additional message
    ctx.follow_up("And another thing...").await?;
    
    // Check command type
    if ctx.is_slash_command() {
        // This is a slash command
    }
    
    // Get user info
    let username = &ctx.user.username;
    let user_id = &ctx.user.id;
    
    Ok(())
}
```

---

## Complete Example

See `examples/full_bot.rs` for a complete example with all features!

```rust
use nextgenrs::prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .prefix("!")
        // Commands
        .command(PingCommand)
        .prefix_command(HelpCommand)
        .hybrid_command(InfoCommand)
        // Interactions
        .button(ClickButton)
        .modal(FeedbackModal)
        .select(ColorSelect);
    
    app.run(std::env::var("DISCORD_TOKEN")?).await?;
    Ok(())
}
```

---

For more examples, see the `/examples` directory!