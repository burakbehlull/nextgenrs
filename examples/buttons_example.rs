//! Button interaction example

use nextgenrs::prelude::*;

// Button Command - Creates buttons
struct ButtonDemoCommand;

#[async_trait::async_trait]
impl SlashCommand for ButtonDemoCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("buttons").description("Show interactive buttons")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        // Note: Button sending will be added with message component builders
        ctx.reply("Click the button below! (Button creation API coming soon)")
            .await?;
        Ok(())
    }
}

// Button Handlers
struct SuccessButton;

#[async_trait::async_trait]
impl ButtonHandler for SuccessButton {
    fn custom_id(&self) -> &str {
        "success_btn"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("✅ Success! You clicked the success button!").await?;
        Ok(())
    }
}

struct DangerButton;

#[async_trait::async_trait]
impl ButtonHandler for DangerButton {
    fn custom_id(&self) -> &str {
        "danger_btn"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("⚠️ Danger! Are you sure about this?").await?;
        Ok(())
    }
}

struct PrimaryButton;

#[async_trait::async_trait]
impl ButtonHandler for PrimaryButton {
    fn custom_id(&self) -> &str {
        "primary_btn"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("🔵 Primary action executed!").await?;
        Ok(())
    }
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let token = std::env::var("DISCORD_TOKEN")?;

    let mut app = App::new()
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES)
        .command(ButtonDemoCommand)
        .button(SuccessButton)
        .button(DangerButton)
        .button(PrimaryButton);

    tracing::info!("🔘 Button example bot started!");
    tracing::info!("Use /buttons to see button examples");

    app.run(&token).await?;

    Ok(())
}
