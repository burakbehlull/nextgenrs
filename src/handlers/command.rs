//! Command handler types

use crate::builders::SlashCommandBuilder;
use crate::error::Result;
use crate::structures::Context;
use async_trait::async_trait;

/// Slash command handler
#[async_trait]
pub trait SlashCommand: Send + Sync {
    /// Command data (builder)
    fn data(&self) -> SlashCommandBuilder;

    /// Execute the command
    async fn run(&self, ctx: &Context) -> Result<()>;
}

/// Hybrid command (works as both prefix and slash)
#[async_trait]
pub trait HybridCommand: Send + Sync {
    /// Command name
    fn name(&self) -> &str;

    /// Command description
    fn description(&self) -> &str;

    /// Execute the command
    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()>;
}
