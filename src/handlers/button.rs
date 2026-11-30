//! Button handler

use crate::error::Result;
use crate::structures::Context;
use async_trait::async_trait;

/// Button interaction handler
#[async_trait]
pub trait ButtonHandler: Send + Sync {
    /// Custom ID of the button
    fn custom_id(&self) -> &str;

    /// Execute when button is clicked
    async fn run(&self, ctx: &Context) -> Result<()>;
}
