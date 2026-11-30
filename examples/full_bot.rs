//! Full-featured bot example with all component types

use nextgenrs::prelude::*;

// ============ SLASH COMMAND ============
struct PingCommand;

#[async_trait::async_trait]
impl SlashCommand for PingCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("ping").description("Check bot latency")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🏓 Pong! Bot is online!").await?;
        Ok(())
    }
}

// ============ PREFIX COMMAND ============
struct HelloCommand;

#[async_trait::async_trait]
impl PrefixCommand for HelloCommand {
    fn name(&self) -> &str {
        "hello"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["hi", "hey"]
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        let name = args.first().map(|s| s.as_str()).unwrap_or("World");
        ctx.reply(format!("👋 Hello, {}!", name)).await?;
        Ok(())
    }
}

// ============ HYBRID COMMAND ============
struct InfoCommand;

#[async_trait::async_trait]
impl HybridCommand for InfoCommand {
    fn name(&self) -> &str {
        "info"
    }

    fn description(&self) -> &str {
        "Get bot information"
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply("ℹ️ NextGenRS Bot - Rust Discord Bot Framework\n🦀 Fast, type-safe, and powerful!")
            .await?;
        Ok(())
    }
}

// ============ BUTTON HANDLER ============
struct ClickMeButton;

#[async_trait::async_trait]
impl ButtonHandler for ClickMeButton {
    fn custom_id(&self) -> &str {
        "click_me"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🎉 Button clicked! You pressed the button!").await?;
        Ok(())
    }
}

// ============ MODAL HANDLER ============
struct FeedbackModal;

#[async_trait::async_trait]
impl ModalHandler for FeedbackModal {
    fn custom_id(&self) -> &str {
        "feedback_modal"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("📝 Thank you for your feedback! We appreciate it.")
            .await?;
        Ok(())
    }
}

// ============ SELECT MENU HANDLER ============
struct ColorSelect;

#[async_trait::async_trait]
impl SelectHandler for ColorSelect {
    fn custom_id(&self) -> &str {
        "color_select"
    }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        let color = values.first().map(|s| s.as_str()).unwrap_or("none");
        ctx.reply(format!("🎨 You selected: {}!", color)).await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    // Initialize logger
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    // Get token from environment
    let token = std::env::var("DISCORD_TOKEN")?;

    // Create app with all components registered
    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .prefix("!") // Set prefix for prefix commands
        // Register slash command
        .command(PingCommand)
        // Register prefix command
        .prefix_command(HelloCommand)
        // Register hybrid command (works as both !info and /info)
        .hybrid_command(InfoCommand)
        // Register button handler
        .button(ClickMeButton)
        // Register modal handler
        .modal(FeedbackModal)
        // Register select menu handler
        .select(ColorSelect);

    tracing::info!("🦀 Starting NextGenRS bot with all features...");
    tracing::info!("📝 Slash Commands: /ping, /info");
    tracing::info!("💬 Prefix Commands: !hello, !hi, !hey, !info");
    tracing::info!("🔘 Button: click_me");
    tracing::info!("📋 Modal: feedback_modal");
    tracing::info!("📃 Select: color_select");

    // Run the bot
    app.run(&token).await?;

    Ok(())
}
