//! REST API client for Discord

use crate::error::{Error, Result};
use reqwest::{Client, Method};
use serde::{de::DeserializeOwned, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

const API_BASE: &str = "https://discord.com/api/v10";
const USER_AGENT: &str = concat!("nextgenrs/", env!("CARGO_PKG_VERSION"));

/// REST API client
#[derive(Debug, Clone)]
pub struct RestClient {
    client: Client,
    token: Arc<RwLock<Option<String>>>,
}

impl RestClient {
    /// Create a new REST client
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .user_agent(USER_AGENT)
                .build()
                .expect("Failed to create HTTP client"),
            token: Arc::new(RwLock::new(None)),
        }
    }

    /// Set the bot token
    pub async fn set_token(&self, token: impl Into<String>) {
        let mut t = self.token.write().await;
        *t = Some(token.into());
    }

    /// Get the bot token
    async fn get_token(&self) -> Result<String> {
        let token = self.token.read().await;
        token.as_ref().cloned().ok_or_else(|| Error::InvalidToken)
    }

    /// Make a GET request
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.request(Method::GET, path, None::<&()>).await
    }

    /// Make a POST request
    pub async fn post<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
        self.request(Method::POST, path, Some(body)).await
    }

    /// Make a PUT request
    pub async fn put<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
        self.request(Method::PUT, path, Some(body)).await
    }

    /// Make a PATCH request
    pub async fn patch<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: B) -> Result<T> {
        self.request(Method::PATCH, path, Some(body)).await
    }

    /// Make a DELETE request
    pub async fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.request(Method::DELETE, path, None::<&()>).await
    }

    /// Make a generic request
    pub async fn request<T: DeserializeOwned, B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<B>,
    ) -> Result<T> {
        let token = self.get_token().await?;
        let url = format!("{}{}", API_BASE, path);

        let mut req = self
            .client
            .request(method.clone(), &url)
            .header("Authorization", format!("Bot {}", token))
            .header("Content-Type", "application/json");

        if let Some(body) = body {
            req = req.json(&body);
        }

        tracing::debug!("{} {}", method, path);

        let res = req.send().await?;
        let status = res.status();

        if !status.is_success() {
            let error_text = res.text().await.unwrap_or_default();
            tracing::error!("REST API error: {} - {}", status, error_text);
            return Err(Error::rest(format!("HTTP {}: {}", status, error_text)));
        }

        let data = res.json::<T>().await?;
        Ok(data)
    }

    /// Make a request without deserializing response
    pub async fn request_no_response<B: Serialize>(
        &self,
        method: Method,
        path: &str,
        body: Option<B>,
    ) -> Result<()> {
        let token = self.get_token().await?;
        let url = format!("{}{}", API_BASE, path);

        let mut req = self
            .client
            .request(method.clone(), &url)
            .header("Authorization", format!("Bot {}", token))
            .header("Content-Type", "application/json");

        if let Some(body) = body {
            req = req.json(&body);
        }

        tracing::debug!("{} {}", method, path);

        let res = req.send().await?;
        let status = res.status();

        if !status.is_success() {
            let error_text = res.text().await.unwrap_or_default();
            tracing::error!("REST API error: {} - {}", status, error_text);
            return Err(Error::rest(format!("HTTP {}: {}", status, error_text)));
        }

        Ok(())
    }
}

impl Default for RestClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rest_client_creation() {
        let client = RestClient::new();
        assert!(client.token.try_read().is_ok());
    }
}
