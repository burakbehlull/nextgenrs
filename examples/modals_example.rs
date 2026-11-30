//! Modal interaction example

use nextgenrs::prelude::*;

// Command that shows a modal
struct FeedbackCommand;

#[async_trait::async_trait]
impl SlashCommand for FeedbackCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("feedback").description("Submit feedback")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        // Build modal
        let _modal = ModalBuilder::new("feedback_modal", "Feedback Form")
            .add_text_input("feedback_title", "Title")
            .add_paragraph("feedback_content", "Your Feedback");

        // Note: Modal showing API will be added
        ctx.reply("Modal API: Modal will be shown here").await?;
        Ok(())
    }
}

// Modal Handler
struct FeedbackModalHandler;

#[async_trait::async_trait]
impl ModalHandler for FeedbackModalHandler {
    fn custom_id(&self) -> &str {
        "feedback_modal"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        // Parse modal values from interaction data
        ctx.reply("📝 Thank you for your feedback! We've received your submission.")
            .await?;
        Ok(())
    }
}

// Survey Command
struct SurveyCommand;

#[async_trait::async_trait]
impl SlashCommand for SurveyCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("survey").description("Fill out a survey")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        let _modal = ModalBuilder::new("survey_modal", "Quick Survey")
            .add_text_input("name", "Your Name")
            .add_text_input("email", "Email Address")
            .add_paragraph("comments", "Additional Comments");

        ctx.reply("Survey modal API coming soon").await?;
        Ok(())
    }
}

struct SurveyModalHandler;

#[async_trait::async_trait]
impl ModalHandler for SurveyModalHandler {
    fn custom_id(&self) -> &str {
        "survey_modal"
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        ctx.reply("✅ Survey submitted successfully! Thank you for participating.")
            .await?;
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
        .intents(Intents::GUILDS)
        .command(FeedbackCommand)
        .command(SurveyCommand)
        .modal(FeedbackModalHandler)
        .modal(SurveyModalHandler);

    tracing::info!("📋 Modal example bot started!");
    tracing::info!("Commands: /feedback, /survey");

    app.run(&token).await?;

    Ok(())
}
