//! Prefix command handler

use crate::error::Result;
use crate::structures::Context;
use async_trait::async_trait;

/// Prefix command handler
#[async_trait]
pub trait PrefixCommand: Send + Sync {
    /// Command name
    fn name(&self) -> &str;

    /// Command aliases
    fn aliases(&self) -> Vec<&str> {
        Vec::new()
    }

    /// Execute the command
    async fn run(&self, ctx: &Context, args: Vec<String>) -> Result<()>;
}
