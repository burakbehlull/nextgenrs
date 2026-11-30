//! Prefix commands example

use nextgenrs::prelude::*;

// Simple prefix command
struct PingCommand;

#[async_trait::async_trait]
impl PrefixCommand for PingCommand {
    fn name(&self) -> &str {
        "ping"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["p", "pong"]
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply("🏓 Pong!").await?;
        Ok(())
    }
}

// Command with arguments
struct SayCommand;

#[async_trait::async_trait]
impl PrefixCommand for SayCommand {
    fn name(&self) -> &str {
        "say"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        if args.is_empty() {
            ctx.reply("❌ Please provide text to say!").await?;
            return Ok(());
        }

        let text = args.join(" ");
        ctx.reply(text).await?;
        Ok(())
    }
}

// Command with multiple aliases
struct HelpCommand;

#[async_trait::async_trait]
impl PrefixCommand for HelpCommand {
    fn name(&self) -> &str {
        "help"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["h", "commands", "?"]
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        ctx.reply(
            "📚 **Available Commands:**\n\
             • `!ping` (aliases: p, pong) - Check bot latency\n\
             • `!say <text>` - Make the bot say something\n\
             • `!help` (aliases: h, commands, ?) - Show this help message\n\
             • `!userinfo [@user]` - Get user information\n\
             • `!clear <amount>` - Clear messages (admin only)\n\
             \n\
             💡 Use `!<command>` to run a command"
        )
        .await?;
        Ok(())
    }
}

// Command with mentions
struct UserInfoCommand;

#[async_trait::async_trait]
impl PrefixCommand for UserInfoCommand {
    fn name(&self) -> &str {
        "userinfo"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["ui", "user"]
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        let user = &ctx.user;
        
        ctx.reply(format!(
            "👤 **User Information**\n\
             • Username: {}#{}\n\
             • ID: {}\n\
             • Account Created: <t:{}:R>",
            user.username,
            user.discriminator,
            user.id,
            // Snowflake to timestamp calculation
            (user.id.parse::<u64>().unwrap_or(0) >> 22) + 1420070400000
        ))
        .await?;
        Ok(())
    }
}

// Admin command example
struct ClearCommand;

#[async_trait::async_trait]
impl PrefixCommand for ClearCommand {
    fn name(&self) -> &str {
        "clear"
    }

    fn aliases(&self) -> Vec<&str> {
        vec!["purge", "delete"]
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        // Note: Permission checking will be added
        if args.is_empty() {
            ctx.reply("❌ Usage: !clear <amount>").await?;
            return Ok(());
        }

        let amount: usize = match args[0].parse() {
            Ok(n) if n > 0 && n <= 100 => n,
            _ => {
                ctx.reply("❌ Amount must be between 1 and 100").await?;
                return Ok(());
            }
        };

        ctx.reply(format!("🗑️ Clearing {} messages... (API coming soon)", amount))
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
        .intents(Intents::GUILDS | Intents::GUILD_MESSAGES | Intents::MESSAGE_CONTENT)
        .prefix("!") // Set command prefix
        .prefix_command(PingCommand)
        .prefix_command(SayCommand)
        .prefix_command(HelpCommand)
        .prefix_command(UserInfoCommand)
        .prefix_command(ClearCommand);

    tracing::info!("💬 Prefix commands example bot started!");
    tracing::info!("Prefix: !");
    tracing::info!("Commands: ping, say, help, userinfo, clear");
    tracing::info!("Try: !help");

    app.run(&token).await?;

    Ok(())
}
