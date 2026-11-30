//! Error types for nextgenrs

/// Result type alias for nextgenrs operations
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for nextgenrs
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// HTTP/REST API error
    #[error("REST API error: {0}")]
    Rest(String),

    /// Gateway/WebSocket error
    #[error("Gateway error: {0}")]
    Gateway(String),

    /// JSON serialization/deserialization error
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// HTTP request error
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// WebSocket error
    #[error("WebSocket error: {0}")]
    WebSocket(String),

    /// Invalid token
    #[error("Invalid bot token")]
    InvalidToken,

    /// Command not found
    #[error("Command not found: {0}")]
    CommandNotFound(String),

    /// Permission denied
    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    /// Invalid interaction
    #[error("Invalid interaction: {0}")]
    InvalidInteraction(String),

    /// Modal error
    #[error("Modal error: {0}")]
    Modal(String),

    /// Context error
    #[error("Context error: {0}")]
    Context(String),

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Generic error
    #[error("{0}")]
    Other(String),
}

impl Error {
    /// Create a new REST error
    pub fn rest<S: Into<String>>(msg: S) -> Self {
        Self::Rest(msg.into())
    }

    /// Create a new Gateway error
    pub fn gateway<S: Into<String>>(msg: S) -> Self {
        Self::Gateway(msg.into())
    }

    /// Create a new WebSocket error
    pub fn websocket<S: Into<String>>(msg: S) -> Self {
        Self::WebSocket(msg.into())
    }

    /// Create a new generic error
    pub fn other<S: Into<String>>(msg: S) -> Self {
        Self::Other(msg.into())
    }
}

impl From<String> for Error {
    fn from(s: String) -> Self {
        Self::Other(s)
    }
}

impl From<&str> for Error {
    fn from(s: &str) -> Self {
        Self::Other(s.to_string())
    }
}
