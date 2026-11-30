//! Hybrid commands example (works as both prefix and slash)

use nextgenrs::prelude::*;

// Hybrid Command - Works as both !echo and /echo
struct EchoCommand;

#[async_trait::async_trait]
impl HybridCommand for EchoCommand {
    fn name(&self) -> &str {
        "echo"
    }

    fn description(&self) -> &str {
        "Repeat what you say"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        if args.is_empty() {
            ctx.reply("❌ Please provide text to echo!").await?;
            return Ok(());
        }

        let text = args.join(" ");
        ctx.reply(format!("🔊 {}", text)).await?;
        Ok(())
    }
}

// Hybrid Command - Math calculator
struct CalcCommand;

#[async_trait::async_trait]
impl HybridCommand for CalcCommand {
    fn name(&self) -> &str {
        "calc"
    }

    fn description(&self) -> &str {
        "Simple calculator"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        if args.len() < 3 {
            ctx.reply("❌ Usage: calc <number> <+|-|*|/> <number>").await?;
            return Ok(());
        }

        let a: f64 = match args[0].parse() {
            Ok(n) => n,
            Err(_) => {
                ctx.reply("❌ First argument must be a number").await?;
                return Ok(());
            }
        };

        let op = &args[1];

        let b: f64 = match args[2].parse() {
            Ok(n) => n,
            Err(_) => {
                ctx.reply("❌ Third argument must be a number").await?;
                return Ok(());
            }
        };

        let result = match op.as_str() {
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => {
                if b == 0.0 {
                    ctx.reply("❌ Cannot divide by zero!").await?;
                    return Ok(());
                }
                a / b
            }
            _ => {
                ctx.reply("❌ Invalid operator! Use +, -, *, or /").await?;
                return Ok(());
            }
        };

        ctx.reply(format!("🧮 Result: {} {} {} = {}", a, op, b, result))
            .await?;
        Ok(())
    }
}

// Hybrid Command - User info
struct WhoAmICommand;

#[async_trait::async_trait]
impl HybridCommand for WhoAmICommand {
    fn name(&self) -> &str {
        "whoami"
    }

    fn description(&self) -> &str {
        "Show your user information"
    }

    async fn run(&self, ctx: &Context, _args: Vec<String>) -> Result<()> {
        let username = &ctx.user.username;
        let discriminator = &ctx.user.discriminator;
        let id = &ctx.user.id;

        ctx.reply(format!(
            "👤 **User Information**\n\
             • Username: {}#{}\n\
             • ID: {}\n\
             • Bot: {}",
            username,
            discriminator,
            id,
            ctx.user.bot
        ))
        .await?;
        Ok(())
    }
}

// Hybrid Command - Reverse text
struct ReverseCommand;

#[async_trait::async_trait]
impl HybridCommand for ReverseCommand {
    fn name(&self) -> &str {
        "reverse"
    }

    fn description(&self) -> &str {
        "Reverse text"
    }

    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()> {
        if args.is_empty() {
            ctx.reply("❌ Please provide text to reverse!").await?;
            return Ok(());
        }

        let text = args.join(" ");
        let reversed: String = text.chars().rev().collect();
        
        ctx.reply(format!("🔄 {}", reversed)).await?;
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
        .prefix("!") // Prefix for text commands
        .hybrid_command(EchoCommand)
        .hybrid_command(CalcCommand)
        .hybrid_command(WhoAmICommand)
        .hybrid_command(ReverseCommand);

    tracing::info!("🔀 Hybrid commands example bot started!");
    tracing::info!("💬 Prefix: ! (e.g., !echo hello)");
    tracing::info!("⚡ Slash: / (e.g., /echo hello)");
    tracing::info!("Commands: echo, calc, whoami, reverse");

    app.run(&token).await?;

    Ok(())
}
