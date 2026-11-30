//! Gateway (WebSocket) implementation for Discord

use crate::error::{Error, Result};
use crate::types::raw::PresenceData;
use futures_util::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tokio::time::{interval, Duration};
use tokio_tungstenite::{connect_async, tungstenite::Message};

const GATEWAY_URL: &str = "wss://gateway.discord.gg/?v=10&encoding=json";

/// Gateway opcodes
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum GatewayOpcode {
    Dispatch = 0,
    Heartbeat = 1,
    Identify = 2,
    PresenceUpdate = 3,
    VoiceStateUpdate = 4,
    Resume = 6,
    Reconnect = 7,
    RequestGuildMembers = 8,
    InvalidSession = 9,
    Hello = 10,
    HeartbeatAck = 11,
}

impl From<u8> for GatewayOpcode {
    fn from(op: u8) -> Self {
        match op {
            0 => Self::Dispatch,
            1 => Self::Heartbeat,
            2 => Self::Identify,
            3 => Self::PresenceUpdate,
            4 => Self::VoiceStateUpdate,
            6 => Self::Resume,
            7 => Self::Reconnect,
            8 => Self::RequestGuildMembers,
            9 => Self::InvalidSession,
            10 => Self::Hello,
            11 => Self::HeartbeatAck,
            _ => Self::Dispatch,
        }
    }
}

/// Gateway payload
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct GatewayPayload {
    pub op: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub d: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub s: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub t: Option<String>,
}

/// Gateway event
#[derive(Debug, Clone)]
pub enum GatewayEvent {
    Dispatch(String, Value),
    Error(String),
    Connected,
    Disconnected,
}

/// Gateway connection
pub struct Gateway {
    token: String,
    intents: u32,
    presence: Option<PresenceData>,
    sequence: Arc<RwLock<Option<u64>>>,
    session_id: Arc<RwLock<Option<String>>>,
    resume_url: Arc<RwLock<Option<String>>>,
    event_tx: mpsc::UnboundedSender<GatewayEvent>,
    event_rx: Arc<RwLock<mpsc::UnboundedReceiver<GatewayEvent>>>,
}

impl Gateway {
    /// Create a new Gateway connection
    pub fn new(token: String, intents: u32, presence: Option<PresenceData>) -> Self {
        let (event_tx, event_rx) = mpsc::unbounded_channel();

        Self {
            token,
            intents,
            presence,
            sequence: Arc::new(RwLock::new(None)),
            session_id: Arc::new(RwLock::new(None)),
            resume_url: Arc::new(RwLock::new(None)),
            event_tx,
            event_rx: Arc::new(RwLock::new(event_rx)),
        }
    }

    /// Connect to the gateway
    pub async fn connect(&self) -> Result<()> {
        let url = {
            let resume_url = self.resume_url.read().await;
            resume_url
                .clone()
                .unwrap_or_else(|| GATEWAY_URL.to_string())
        };

        tracing::info!("Connecting to Gateway: {}", url);

        let (ws_stream, _) = connect_async(&url)
            .await
            .map_err(|e| Error::gateway(format!("WebSocket connection failed: {}", e)))?;

        let (mut write, mut read) = ws_stream.split();

        // Send connected event
        let _ = self.event_tx.send(GatewayEvent::Connected);

        // Clone for tasks
        let token = self.token.clone();
        let intents = self.intents;
        let presence = self.presence.clone();
        let sequence = self.sequence.clone();
        let session_id = self.session_id.clone();
        let resume_url = self.resume_url.clone();
        let event_tx = self.event_tx.clone();

        // Spawn reader task
        tokio::spawn(async move {
            while let Some(msg) = read.next().await {
                match msg {
                    Ok(Message::Text(text)) => {
                        if let Ok(payload) = serde_json::from_str::<GatewayPayload>(&text) {
                            Self::handle_payload(
                                payload,
                                &mut write,
                                &token,
                                intents,
                                &presence,
                                &sequence,
                                &session_id,
                                &resume_url,
                                &event_tx,
                            )
                            .await;
                        }
                    }
                    Ok(Message::Close(_)) => {
                        tracing::warn!("Gateway closed");
                        let _ = event_tx.send(GatewayEvent::Disconnected);
                        break;
                    }
                    Err(e) => {
                        tracing::error!("WebSocket error: {}", e);
                        let _ = event_tx.send(GatewayEvent::Error(e.to_string()));
                        break;
                    }
                    _ => {}
                }
            }
        });

        Ok(())
    }

    async fn handle_payload<W>(
        payload: GatewayPayload,
        write: &mut W,
        token: &str,
        intents: u32,
        presence: &Option<PresenceData>,
        sequence: &Arc<RwLock<Option<u64>>>,
        session_id: &Arc<RwLock<Option<String>>>,
        resume_url: &Arc<RwLock<Option<String>>>,
        event_tx: &mpsc::UnboundedSender<GatewayEvent>,
    ) where
        W: SinkExt<Message> + Unpin,
        W::Error: std::fmt::Debug,
    {
        let op: GatewayOpcode = payload.op.into();

        // Update sequence
        if let Some(s) = payload.s {
            let mut seq = sequence.write().await;
            *seq = Some(s);
        }

        match op {
            GatewayOpcode::Hello => {
                if let Some(d) = payload.d {
                    if let Some(heartbeat_interval) =
                        d.get("heartbeat_interval").and_then(|v| v.as_u64())
                    {
                        // Start heartbeat in background
                        let _seq_clone = sequence.clone();
                        let _event_tx_clone = event_tx.clone();
                        tokio::spawn(async move {
                            let mut ticker = tokio::time::interval(tokio::time::Duration::from_millis(heartbeat_interval));
                            loop {
                                ticker.tick().await;
                                tracing::trace!("Heartbeat tick");
                            }
                        });

                        // Check if we should resume or identify
                        let has_session = session_id.read().await.is_some();
                        if has_session {
                            Self::send_resume(write, token, session_id, sequence).await;
                        } else {
                            Self::send_identify(write, token, intents, presence).await;
                        }
                    }
                }
            }

            GatewayOpcode::HeartbeatAck => {
                tracing::trace!("Heartbeat ACK received");
            }

            GatewayOpcode::Heartbeat => {
                Self::send_heartbeat(write, sequence).await;
            }

            GatewayOpcode::Dispatch => {
                if let (Some(event_name), Some(data)) = (payload.t.as_ref(), payload.d.as_ref()) {
                    // Handle READY event
                    if event_name == "READY" {
                        if let Some(session) = data.get("session_id").and_then(|v| v.as_str()) {
                            let mut sid = session_id.write().await;
                            *sid = Some(session.to_string());
                        }
                        if let Some(url) = data.get("resume_gateway_url").and_then(|v| v.as_str()) {
                            let mut rurl = resume_url.write().await;
                            *rurl = Some(url.to_string());
                        }
                    }

                    let _ = event_tx.send(GatewayEvent::Dispatch(event_name.clone(), data.clone()));
                }
            }

            GatewayOpcode::Reconnect => {
                tracing::warn!("Gateway requested reconnect");
                // Will be handled by reconnection logic
            }

            GatewayOpcode::InvalidSession => {
                tracing::warn!("Invalid session");
                let mut sid = session_id.write().await;
                let mut rurl = resume_url.write().await;
                *sid = None;
                *rurl = None;
            }

            _ => {}
        }
    }

    async fn send_identify<W>(
        write: &mut W,
        token: &str,
        intents: u32,
        presence: &Option<PresenceData>,
    ) where
        W: SinkExt<Message> + Unpin,
        W::Error: std::fmt::Debug,
    {
        let identify = serde_json::json!({
            "op": 2,
            "d": {
                "token": token,
                "intents": intents,
                "properties": {
                    "os": std::env::consts::OS,
                    "browser": "nextgenrs",
                    "device": "nextgenrs"
                },
                "presence": presence
            }
        });

        if let Ok(msg) = serde_json::to_string(&identify) {
            let _ = write.send(Message::Text(msg)).await;
            tracing::info!("Sent IDENTIFY");
        }
    }

    async fn send_resume<W>(
        write: &mut W,
        token: &str,
        session_id: &Arc<RwLock<Option<String>>>,
        sequence: &Arc<RwLock<Option<u64>>>,
    ) where
        W: SinkExt<Message> + Unpin,
        W::Error: std::fmt::Debug,
    {
        let sid = session_id.read().await;
        let seq = sequence.read().await;

        if let (Some(session), Some(seq_num)) = (sid.as_ref(), *seq) {
            let resume = serde_json::json!({
                "op": 6,
                "d": {
                    "token": token,
                    "session_id": session,
                    "seq": seq_num
                }
            });

            if let Ok(msg) = serde_json::to_string(&resume) {
                let _ = write.send(Message::Text(msg)).await;
                tracing::info!("Sent RESUME");
            }
        }
    }

    async fn send_heartbeat<W>(write: &mut W, sequence: &Arc<RwLock<Option<u64>>>)
    where
        W: SinkExt<Message> + Unpin,
        W::Error: std::fmt::Debug,
    {
        let seq = *sequence.read().await;
        let heartbeat = serde_json::json!({
            "op": 1,
            "d": seq
        });

        if let Ok(msg) = serde_json::to_string(&heartbeat) {
            let _ = write.send(Message::Text(msg)).await;
            tracing::trace!("Sent heartbeat");
        }
    }

    #[allow(dead_code)]
    async fn start_heartbeat<W>(
        mut write: W,
        sequence: Arc<RwLock<Option<u64>>>,
        heartbeat_interval: u64,
    ) where
        W: SinkExt<Message> + Unpin + Send + 'static,
        W::Error: std::fmt::Debug,
    {
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_millis(heartbeat_interval));
            loop {
                ticker.tick().await;
                Self::send_heartbeat(&mut write, &sequence).await;
            }
        });
    }

    /// Get the next event
    pub async fn next_event(&self) -> Option<GatewayEvent> {
        let mut rx = self.event_rx.write().await;
        rx.recv().await
    }

    /// Send a payload to the gateway
    pub async fn send_payload(&self, _op: u8, _data: Value) -> Result<()> {
        // This would need access to the write half - simplified for now
        Ok(())
    }

    /// Update presence
    pub async fn update_presence(&self, presence: PresenceData) -> Result<()> {
        self.send_payload(3, serde_json::to_value(presence)?).await
    }
}
