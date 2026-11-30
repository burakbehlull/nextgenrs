# Getting Started with nextgenrs 🦀

## 📋 Prerequisites

- Rust 1.70 or higher
- A Discord bot token ([Get one here](https://discord.com/developers/applications))

## 🚀 Quick Start

### 1. Install Rust

If you haven't already, install Rust:

```bash
# Windows (PowerShell)
winget install Rustlang.Rust.MSVC

# Or download from: https://rustup.rs/
```

### 2. Create a New Project

```bash
cargo new my-discord-bot
cd my-discord-bot
```

### 3. Add nextgenrs Dependency

Edit `Cargo.toml`:

```toml
[dependencies]
nextgenrs = "0.1"
tokio = { version = "1", features = ["full"] }
dotenv = "0.15"
```

### 4. Create Your Bot

Edit `src/main.rs`:

```rust
use nextgenrs::prelude::*;
use nextgenrs::utils::Logger;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    Logger::init();

    // Load token from .env file
    dotenv::dotenv().ok();
    let token = std::env::var("DISCORD_TOKEN")?;

    // Create app
    let mut app = App::new()
        .intents(Intents::all());

    // Run bot
    println!("🦀 Starting bot...");
    app.run(&token).await?;

    Ok(())
}
```

### 5. Create .env File

```bash
DISCORD_TOKEN=your_bot_token_here
```

### 6. Run Your Bot

```bash
cargo run
```

## 📖 Basic Examples

### Custom Intents

```rust
let intents = Intents::GUILDS 
    | Intents::GUILD_MESSAGES 
    | Intents::MESSAGE_CONTENT;

let mut app = App::new().intents(intents);
```

### With Presence

```rust
use nextgenrs::types::raw::{PresenceData, ActivityData};

let presence = PresenceData {
    status: "online".to_string(),
    activities: vec![ActivityData {
        name: "with Rust 🦀".to_string(),
        activity_type: 0, // Playing
        url: None,
    }],
    afk: false,
    since: None,
};

let mut app = App::new()
    .intents(Intents::all())
    .presence(presence);
```

## 🔧 Development Commands

```bash
# Build the project
cargo build

# Run the bot
cargo run

# Run with release optimizations
cargo run --release

# Check for errors without building
cargo check

# Run tests
cargo test

# Format code
cargo fmt

# Lint code
cargo clippy
```

## 📚 Next Steps

1. **Read the Documentation**: [docs.rs/nextgenrs](https://docs.rs/nextgenrs)
2. **Check Examples**: Look in the `examples/` folder
3. **Join Discord**: Get help from the community
4. **Read the TypeScript Version**: [discordjs-nextgen](https://github.com/burakbehlull/discordjs-nextgen)

## 🐛 Troubleshooting

### "Cannot find DISCORD_TOKEN"

Make sure you have a `.env` file with your bot token:

```
DISCORD_TOKEN=your_actual_bot_token
```

### Compilation Errors

Make sure you have the latest Rust version:

```bash
rustup update
```

### Gateway Connection Issues

1. Check your internet connection
2. Verify your bot token is correct
3. Make sure your bot has the necessary intents enabled in Discord Developer Portal

## 💡 Tips

- Use `cargo check` for faster compile-time error checking
- Enable `--release` mode for production deployment
- Use `tracing::info!()` for logging instead of `println!()`
- Check the TypeScript version for feature parity

## 🔗 Useful Links

- [Rust Book](https://doc.rust-lang.org/book/)
- [Tokio Documentation](https://tokio.rs/)
- [Discord API Documentation](https://discord.com/developers/docs)
- [Original TypeScript Version](https://github.com/burakbehlull/discordjs-nextgen)

---

Happy coding with Rust! 🦀
