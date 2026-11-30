//! Select menu interaction example

use nextgenrs::prelude::*;

// Command that shows select menus
struct ChooseCommand;

#[async_trait::async_trait]
impl SlashCommand for ChooseCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("choose").description("Choose from options")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        // Build select menu
        let _select = SelectMenuBuilder::new("color_select")
            .placeholder("Choose your favorite color")
            .add_option("Red", "red")
            .add_option("Blue", "blue")
            .add_option("Green", "green")
            .add_option("Yellow", "yellow");

        // Note: Select menu sending API will be added
        ctx.reply("Select menu API: Menu will be shown here").await?;
        Ok(())
    }
}

// Select Handler - Color Selection
struct ColorSelectHandler;

#[async_trait::async_trait]
impl SelectHandler for ColorSelectHandler {
    fn custom_id(&self) -> &str {
        "color_select"
    }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        let color = values.first().map(|s| s.as_str()).unwrap_or("none");
        
        let emoji = match color {
            "red" => "🔴",
            "blue" => "🔵",
            "green" => "🟢",
            "yellow" => "🟡",
            _ => "⚪",
        };

        ctx.reply(format!("{} You selected: {}!", emoji, color)).await?;
        Ok(())
    }
}

// Role Select Command
struct RoleCommand;

#[async_trait::async_trait]
impl SlashCommand for RoleCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("roles").description("Select roles")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        let _select = SelectMenuBuilder::role_select("role_select")
            .placeholder("Choose roles")
            .min_values(1)
            .max_values(5);

        ctx.reply("Role select menu API coming soon").await?;
        Ok(())
    }
}

struct RoleSelectHandler;

#[async_trait::async_trait]
impl SelectHandler for RoleSelectHandler {
    fn custom_id(&self) -> &str {
        "role_select"
    }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        ctx.reply(format!("Selected {} role(s)", values.len())).await?;
        Ok(())
    }
}

// User Select Command
struct MentionCommand;

#[async_trait::async_trait]
impl SlashCommand for MentionCommand {
    fn data(&self) -> SlashCommandBuilder {
        SlashCommandBuilder::new("mention").description("Select users to mention")
    }

    async fn run(&self, ctx: &Context) -> Result<()> {
        let _select = SelectMenuBuilder::user_select("user_select")
            .placeholder("Choose users")
            .max_values(3);

        ctx.reply("User select menu API coming soon").await?;
        Ok(())
    }
}

struct UserSelectHandler;

#[async_trait::async_trait]
impl SelectHandler for UserSelectHandler {
    fn custom_id(&self) -> &str {
        "user_select"
    }

    async fn run(&self, ctx: &Context, values: Vec<String>) -> Result<()> {
        ctx.reply(format!("Selected {} user(s)", values.len())).await?;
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
        .command(ChooseCommand)
        .command(RoleCommand)
        .command(MentionCommand)
        .select(ColorSelectHandler)
        .select(RoleSelectHandler)
        .select(UserSelectHandler);

    tracing::info!("📃 Select menu example bot started!");
    tracing::info!("Commands: /choose, /roles, /mention");

    app.run(&token).await?;

    Ok(())
}
