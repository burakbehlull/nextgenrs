//! Logger utility

/// Logger for nextgenrs
pub struct Logger;

impl Logger {
    /// Initialize the logger
    pub fn init() {
        tracing_subscriber::fmt()
            .with_target(false)
            .with_thread_ids(false)
            .with_file(false)
            .init();
    }

    /// Log an info message
    pub fn info(msg: impl AsRef<str>) {
        tracing::info!("{}", msg.as_ref());
    }

    /// Log a success message
    pub fn success(msg: impl AsRef<str>) {
        tracing::info!("✅ {}", msg.as_ref());
    }

    /// Log an error message
    pub fn error(msg: impl AsRef<str>) {
        tracing::error!("❌ {}", msg.as_ref());
    }

    /// Log a warning message
    pub fn warn(msg: impl AsRef<str>) {
        tracing::warn!("⚠️  {}", msg.as_ref());
    }
}
