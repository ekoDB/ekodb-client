//! WebSocket client for real-time subscriptions and chat streaming
//!
//! This module provides WebSocket support for real-time updates, queries,
//! and streaming chat responses with bidirectional client tool callbacks.
//!
//! Uses a single reader loop (dispatcher) that demultiplexes incoming frames
//! to per-request/per-subscription/per-chat channels, avoiding reader contention.

use crate::Record;
use crate::error::{Error, Result};
use futures_util::{SinkExt, StreamExt, stream::SplitSink, stream::SplitStream};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, tungstenite::protocol::Message};
use url::Url;

/// The language a WebSocket text search sends with its options: the server requires the field
/// and uses this value when it is left unset.
const TEXT_SEARCH_LANGUAGE: &str = "english";

/// WebSocket message types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketRequest {
    /// Find all records in a collection
    FindAll {
        #[serde(rename = "messageId")]
        message_id: String,
        payload: FindAllPayload,
    },
    /// Find a record by ID
    FindById {
        #[serde(rename = "messageId")]
        message_id: String,
        payload: FindByIdPayload,
    },
    /// Subscribe to collection changes
    Subscribe {
        #[serde(rename = "messageId")]
        message_id: String,
        payload: SubscribePayload,
    },
    /// Stop receiving mutation notifications for a collection. Best-effort:
    /// the server stops streaming this collection on this connection. The
    /// `messageId` is attached purely so the server's ack carries a correlation
    /// id; it registers no pending request, so the ack is discarded.
    Unsubscribe {
        #[serde(rename = "messageId")]
        message_id: String,
        payload: UnsubscribePayload,
    },
    /// Send a chat message for streaming response
    ChatSend { payload: ChatSendPayload },
    /// Register client-side tools for a chat session
    RegisterClientTools { payload: RegisterClientToolsPayload },
    /// Return result of a client-side tool execution
    ClientToolResult { payload: ClientToolResultPayload },
    /// Cancel an in-flight chat stream. Server fires the matching
    /// `CancellationToken`, aborts the LLM HTTP call, and skips
    /// persisting the assistant message. No-op if no stream is
    /// currently in flight for the given chat_id.
    CancelChat { payload: CancelChatPayload },
    /// Stateless raw LLM completion (no session, no history, no RAG).
    /// Mirrors POST /api/chat/complete. Response: Success { data: { "content": "..." } }.
    /// The fields go in `payload` and the `messageId` beside it, as every other
    /// request carries them, so the server can read the request and the reply is
    /// routed back to the caller (#413).
    RawComplete {
        #[serde(rename = "messageId")]
        message_id: String,
        payload: RawCompletePayload,
    },
}

/// The fields of a [`WebSocketRequest::RawComplete`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawCompletePayload {
    pub system_prompt: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindAllPayload {
    pub collection: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindByIdPayload {
    pub collection: String,
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscribePayload {
    pub collection: String,
    /// Optional filter: only receive mutations where this field matches the value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_field: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub filter_value: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnsubscribePayload {
    pub collection: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatSendPayload {
    pub chat_id: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bypass_ripple: Option<bool>,
    /// Client-side tool definitions to merge with ekoDB's built-in tools.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_tools: Option<Vec<ClientToolDefinition>>,
    /// Maximum tool-calling iterations for this message.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_iterations: Option<u32>,
    /// Server-side tools that require client confirmation before execution.
    /// The server sends a ClientToolCall for these; client approves/denies via ClientToolResult.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirm_tools: Option<Vec<String>>,
    /// Server-side tools to exclude from the LLM's tool list.
    /// Denied tools are filtered out so the LLM never sees or attempts to call them.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exclude_tools: Option<Vec<String>>,
}

/// Definition of a client-side tool that ekoDB can route back to the client.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientToolDefinition {
    /// Tool name (must not conflict with ekoDB built-in tool names)
    pub name: String,
    /// Human-readable description for the LLM
    pub description: String,
    /// JSON Schema describing the tool's parameters
    pub parameters: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterClientToolsPayload {
    pub chat_id: String,
    pub tools: Vec<ClientToolDefinition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientToolResultPayload {
    pub chat_id: String,
    pub call_id: String,
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Payload for the `CancelChat` WS request. Mirrors the server-side
/// `WebSocketMessage::CancelChat` shape so a single chat_id field
/// is enough to address the in-flight stream.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CancelChatPayload {
    pub chat_id: String,
}

/// WebSocket response types from the server
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum WebSocketResponse {
    Success {
        payload: ResponsePayload,
        /// Server-echoed messageId for request-response correlation (top-level)
        #[serde(rename = "messageId", default)]
        message_id: Option<String>,
    },
    Error {
        code: u16,
        message: String,
        /// Server-echoed messageId for request-response correlation (top-level)
        #[serde(rename = "messageId", default)]
        message_id: Option<String>,
    },
    /// Schema change notification from server (collection config changed)
    SchemaChanged { payload: SchemaChangedPayload },
    /// A streamed text chunk from the LLM
    ChatStreamChunk { payload: ChatStreamChunkPayload },
    /// Final message after streaming completes
    ChatStreamEnd { payload: ChatStreamEndPayload },
    /// Error during chat streaming
    ChatStreamError { payload: ChatStreamErrorPayload },
    /// Mutation notification from a subscription
    MutationNotification {
        payload: MutationNotificationPayload,
    },
    /// Server requests the client to execute a tool
    ClientToolCall { payload: ClientToolCallPayload },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponsePayload {
    pub data: Value,
    /// Server echoes back the message_id for request-response correlation
    #[serde(rename = "messageId", default)]
    pub message_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaChangedPayload {
    pub collection: String,
    pub version: u64,
    pub primary_key_alias: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStreamChunkPayload {
    pub chat_id: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStreamEndPayload {
    pub chat_id: String,
    pub message_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub token_usage: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_call_history: Option<Value>,
    pub execution_time_ms: u64,
    /// Model's context window size in tokens (for client display).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_window: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatStreamErrorPayload {
    pub chat_id: String,
    /// What the server put under `error`: text when the failure has a
    /// message, but tolerated in any shape — a structured value is still an
    /// error, read through the same text rule as the SSE route
    /// ([`ChatStreamError::from`]).
    #[serde(default)]
    pub error: Value,
    /// A message under `message` instead of `error`, when the server sends
    /// that.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    /// The provider-failure classification (`provider_auth_failed`, …), when
    /// the failure was the LLM provider's answer. Absent otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// The provider's own HTTP status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_status: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retry_after_secs: Option<u64>,
}

/// Why a chat stream failed: the message the stream always carried, plus the
/// server's classification when the failure was the LLM provider's answer —
/// `error_kind` (`provider_auth_failed`, `provider_permission_denied`,
/// `provider_billing`, `provider_rate_limited`, `provider_unavailable`,
/// `provider_unreachable`, `provider_not_configured`,
/// `provider_request_error`), `provider`, the provider's own
/// `provider_status`, and `retry_after_secs` on a rate limit. A transport
/// failure or a plain server error carries the message alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatStreamError {
    pub message: String,
    pub error_kind: Option<String>,
    pub provider: Option<String>,
    pub provider_status: Option<u16>,
    pub retry_after_secs: Option<u64>,
}

/// The text of a stream error, on every route: the first of `error` /
/// `message` that is a non-empty string, else a fixed fallback. A structured
/// `error` value or a blank string is not a message, so the text is never
/// empty and never a JSON dump.
fn stream_error_text(error: Option<&Value>, message: Option<&str>) -> String {
    let text = |value: Option<&str>| value.filter(|s| !s.is_empty()).map(str::to_string);
    text(error.and_then(Value::as_str))
        .or_else(|| text(message))
        .unwrap_or_else(|| "Unknown error".to_string())
}

impl ChatStreamError {
    /// Read an SSE `error` event's data. `None` when the frame is not an error.
    pub fn from_event(event: &Value) -> Option<Self> {
        // The `error` key is what makes a default-named frame an error;
        // its value is the message only when it is text.
        let error = event.get("error").filter(|value| !value.is_null())?;
        let message = stream_error_text(Some(error), event.get("message").and_then(Value::as_str));
        Some(Self::with_message(message, event))
    }

    /// A frame the server named `error`: the message is `error`, else
    /// `message`, else a fixed fallback — the frame is an error whatever its
    /// payload calls the text.
    pub fn from_error_event(event: &Value) -> Self {
        let message = stream_error_text(
            event.get("error"),
            event.get("message").and_then(Value::as_str),
        );
        Self::with_message(message, event)
    }

    fn with_message(message: String, event: &Value) -> Self {
        let text = |key: &str| event.get(key).and_then(Value::as_str).map(str::to_string);
        Self {
            message,
            error_kind: text("error_kind"),
            provider: text("provider"),
            provider_status: event
                .get("provider_status")
                .and_then(Value::as_u64)
                .and_then(|status| u16::try_from(status).ok()),
            retry_after_secs: event.get("retry_after_secs").and_then(Value::as_u64),
        }
    }

    /// True when the server classified the failure as the LLM provider's
    /// answer — the case a caller can act on (fix the key, wait, add credit).
    pub fn is_provider_failure(&self) -> bool {
        self.error_kind.is_some()
    }
}

impl From<String> for ChatStreamError {
    fn from(message: String) -> Self {
        Self {
            message,
            error_kind: None,
            provider: None,
            provider_status: None,
            retry_after_secs: None,
        }
    }
}

impl From<ChatStreamErrorPayload> for ChatStreamError {
    fn from(payload: ChatStreamErrorPayload) -> Self {
        Self {
            message: stream_error_text(Some(&payload.error), payload.message.as_deref()),
            error_kind: payload.error_kind,
            provider: payload.provider,
            provider_status: payload.provider_status,
            retry_after_secs: payload.retry_after_secs,
        }
    }
}

impl std::fmt::Display for ChatStreamError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ChatStreamError {}

// The error used to be the bare message `String`. These keep the code that
// treated it as text compiling: `eprintln!("{e}")`, `e.to_string()`,
// `e == "…"`, `e.contains(..)`, `String::from(e)`, `Box<dyn Error>::from(e)`.
// Only code that binds the payload AS a `String` by type still changes.
impl std::ops::Deref for ChatStreamError {
    type Target = str;
    fn deref(&self) -> &str {
        &self.message
    }
}

impl AsRef<str> for ChatStreamError {
    fn as_ref(&self) -> &str {
        &self.message
    }
}

impl PartialEq<str> for ChatStreamError {
    fn eq(&self, other: &str) -> bool {
        self.message == other
    }
}

impl PartialEq<&str> for ChatStreamError {
    fn eq(&self, other: &&str) -> bool {
        self.message == *other
    }
}

impl PartialEq<String> for ChatStreamError {
    fn eq(&self, other: &String) -> bool {
        &self.message == other
    }
}

impl From<ChatStreamError> for String {
    fn from(err: ChatStreamError) -> Self {
        err.message
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MutationNotificationPayload {
    pub collection: String,
    pub event: String,
    pub record_ids: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<Value>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientToolCallPayload {
    pub chat_id: String,
    pub call_id: String,
    pub tool_name: String,
    pub arguments: Value,
}

/// Event emitted by the chat stream listener
#[derive(Debug, Clone)]
pub enum ChatStreamEvent {
    /// A text chunk from the LLM
    Chunk(String),
    /// Stream completed with metadata
    End {
        message_id: String,
        token_usage: Option<Value>,
        tool_call_history: Option<Value>,
        execution_time_ms: u64,
        context_window: Option<u32>,
    },
    /// Server requests the client to execute a tool.
    /// The client must call `send_tool_result()` with the result.
    ToolCall {
        call_id: String,
        tool_name: String,
        arguments: Value,
    },
    /// An error occurred during streaming. `Display` is the message; the
    /// provider-failure classification, when the server sent one, is on the
    /// fields.
    Error(ChatStreamError),
}

type WsWrite = SplitSink<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>, Message>;
type WsRead = SplitStream<WebSocketStream<MaybeTlsStream<tokio::net::TcpStream>>>;

/// Shared state for the dispatcher to route messages
struct DispatchState {
    /// One-shot channels for request-response (keyed by message_id)
    pending_requests: HashMap<String, tokio::sync::oneshot::Sender<WebSocketResponse>>,
    /// Subscription channels: (collection_name, sender) — only matching notifications are routed
    subscription_senders: Vec<(
        String,
        tokio::sync::mpsc::Sender<MutationNotificationPayload>,
    )>,
    /// Chat stream channels (keyed by chat_id)
    chat_senders: HashMap<String, tokio::sync::mpsc::Sender<ChatStreamEvent>>,
    /// Dedicated ack channel for register_client_tools (protocol has no messageId for this)
    register_tools_ack: Option<tokio::sync::oneshot::Sender<WebSocketResponse>>,
    /// Optional schema cache to invalidate on SchemaChanged events
    schema_cache: Option<std::sync::Arc<crate::schema_cache::SchemaCache>>,
}

/// Turn a `WebSocketResponse::Error` into the client's error.
///
/// A server error frame carries an HTTP-style status (`401`, `500`, ...) and
/// becomes `Error::Api` with that code. Code `0` is the code the client puts on
/// the errors it sends its own waiters when the socket drops, so it becomes
/// `Error::Connection`.
fn frame_error(code: u16, message: String) -> Error {
    if code == 0 {
        Error::Connection(message)
    } else {
        Error::api(code, message)
    }
}

/// WebSocket client for real-time communication with persistent connection.
///
/// Uses a single dispatcher task that reads all incoming frames and routes them
/// to the appropriate consumer (request-response, subscription, or chat stream).
/// The writer is held in a separate mutex so sends never block on reads.
#[derive(Clone)]
pub struct WebSocketClient {
    ws_url: Url,
    credential: Credential,
    writer: Arc<Mutex<Option<WsWrite>>>,
    dispatch: Arc<Mutex<DispatchState>>,
    connected: Arc<Mutex<bool>>,
    /// Negotiated wire format for the live connection: `true` once the server has
    /// acked MessagePack via the Hello/Welcome handshake, otherwise JSON text.
    /// Set per-connection in `ensure_connected`; read by the send + dispatch paths.
    /// Defaults to text, so against an older server (which never acks msgpack) the
    /// client stays on JSON — fully back-compatible.
    binary: Arc<std::sync::atomic::AtomicBool>,
}

/// What a connection authenticates with.
#[derive(Clone)]
enum Credential {
    /// One token, sent at every connect and reconnect.
    Token(String),
    /// A client's auth manager, asked at every connect and reconnect.
    Auth(Arc<crate::auth::AuthManager>),
}

impl WebSocketClient {
    /// Create a new WebSocket client
    pub fn new(ws_url: impl AsRef<str>, token: impl Into<String>) -> Result<Self> {
        Self::with_credential(ws_url, Credential::Token(token.into()))
    }

    /// Create a client that asks `auth` for its token at every connect and
    /// reconnect, and once more when the server answers the handshake 401.
    pub(crate) fn with_auth(
        ws_url: impl AsRef<str>,
        auth: Arc<crate::auth::AuthManager>,
    ) -> Result<Self> {
        Self::with_credential(ws_url, Credential::Auth(auth))
    }

    fn with_credential(ws_url: impl AsRef<str>, credential: Credential) -> Result<Self> {
        let ws_url = Url::parse(ws_url.as_ref())?;
        Ok(Self {
            ws_url,
            credential,
            writer: Arc::new(Mutex::new(None)),
            dispatch: Arc::new(Mutex::new(DispatchState {
                pending_requests: HashMap::new(),
                subscription_senders: Vec::new(),
                chat_senders: HashMap::new(),
                register_tools_ack: None,
                schema_cache: None,
            })),
            connected: Arc::new(Mutex::new(false)),
            binary: Arc::new(std::sync::atomic::AtomicBool::new(false)),
        })
    }

    /// Ensure we have an active connection, reconnecting if needed
    pub(crate) async fn ensure_connected(&self) -> Result<()> {
        // Quick check: if connected, return
        {
            let w = self.writer.lock().await;
            let c = self.connected.lock().await;
            if w.is_some() && *c {
                return Ok(());
            }
        }

        // Clear stale state if partially connected
        {
            *self.writer.lock().await = None;
            *self.connected.lock().await = false;
        }

        // Create new connection - append /api/ws path if not present
        let mut url = self.ws_url.clone();
        if !url.path().contains("/api/ws") {
            url.set_path("/api/ws");
        }

        // A handshake answered 401 is sent once more with a replaced token when
        // an auth manager supplies it. A fixed token has nothing to replace it.
        let mut rejected: Option<String> = None;
        let ws_stream = loop {
            let token = match (&self.credential, &rejected) {
                (Credential::Token(token), _) => token.clone(),
                (Credential::Auth(auth), None) => auth.get_token().await?,
                (Credential::Auth(auth), Some(rejected)) => auth.refresh_rejected(rejected).await?,
            };

            // Create request with Authorization header
            let request = tokio_tungstenite::tungstenite::http::Request::builder()
                .uri(url.as_str())
                .header("Authorization", format!("Bearer {token}"))
                .header("Host", url.host_str().unwrap_or("localhost"))
                .header("Connection", "Upgrade")
                .header("Upgrade", "websocket")
                .header("Sec-WebSocket-Version", "13")
                .header(
                    "Sec-WebSocket-Key",
                    tokio_tungstenite::tungstenite::handshake::client::generate_key(),
                )
                .body(())
                .map_err(|e| Error::WebSocket(e.to_string()))?;

            match crate::tls::connect_websocket(request).await {
                Ok((ws_stream, _)) => break ws_stream,
                Err(tokio_tungstenite::tungstenite::Error::Http(response))
                    if response.status().as_u16() == 401
                        && rejected.is_none()
                        && matches!(self.credential, Credential::Auth(_)) =>
                {
                    rejected = Some(token);
                }
                Err(e) => return Err(crate::redirect::websocket_error(e, &url)),
            }
        };

        let (mut write, mut read) = ws_stream.split();

        // Capability handshake (transparent to callers): offer msgpack and, if the
        // server welcomes it, use binary frames for the life of this connection.
        // Fully back-compatible — an older server replies with an Error (not a
        // Welcome), or anything we can't read as a `Welcome { format: "msgpack" }`,
        // and the connection stays on JSON text. The Welcome (or the old server's
        // Error) is the first frame and is consumed here, before the dispatcher
        // starts, so it never leaks into the response stream.
        let hello = serde_json::json!({"type":"Hello","payload":{"formats":["msgpack","json"]}});
        let negotiated_binary = match write
            .send(Message::Text(serde_json::to_string(&hello)?.into()))
            .await
        {
            Ok(()) => Self::read_welcome_acks_msgpack(&mut read).await,
            Err(_) => false,
        };
        self.binary
            .store(negotiated_binary, std::sync::atomic::Ordering::Relaxed);

        *self.writer.lock().await = Some(write);
        *self.connected.lock().await = true;

        // Spawn the single dispatcher task that reads all incoming frames
        self.spawn_dispatcher(read);

        Ok(())
    }

    /// Read the first frame and report whether it is a `Welcome` that acks msgpack.
    /// Any other outcome — an old server's Error, a non-Welcome, a closed stream,
    /// or a timeout — returns false (stay on JSON text). Bounded by a short timeout
    /// so a server that silently ignores the Hello can't hang the connect.
    async fn read_welcome_acks_msgpack(read: &mut WsRead) -> bool {
        // The read returns as soon as the Welcome arrives, so this only caps the
        // wait when NO Welcome comes (a silent/old server). 2s comfortably exceeds
        // the handshake round-trip even on high-latency links while keeping that
        // stall short.
        let Ok(Some(Ok(msg))) =
            tokio::time::timeout(std::time::Duration::from_secs(2), read.next()).await
        else {
            return false;
        };
        let text = match msg.into_text() {
            Ok(t) => t.to_string(),
            Err(_) => return false,
        };
        matches!(
            serde_json::from_str::<serde_json::Value>(&text),
            Ok(v) if v.get("type").and_then(|t| t.as_str()) == Some("Welcome")
                && v.get("payload")
                    .and_then(|p| p.get("format"))
                    .and_then(|f| f.as_str()) == Some("msgpack")
        )
    }

    /// Spawn the single reader loop that demultiplexes incoming frames
    fn spawn_dispatcher(&self, mut read: WsRead) {
        let dispatch = self.dispatch.clone();
        let writer = self.writer.clone();
        let connected = self.connected.clone();

        tokio::spawn(async move {
            loop {
                match read.next().await {
                    Some(Ok(msg)) => {
                        // Decode the response from either a binary (msgpack) or a
                        // text (JSON) frame — the connection's negotiated format,
                        // handled defensively for both.
                        let response: WebSocketResponse = if msg.is_binary() {
                            match rmp_serde::from_slice(&msg.into_data()) {
                                Ok(r) => r,
                                Err(_) => continue,
                            }
                        } else {
                            let text = match msg.into_text() {
                                Ok(t) if !t.is_empty() => t.to_string(),
                                _ => continue,
                            };
                            match serde_json::from_str(&text) {
                                Ok(r) => r,
                                Err(_) => continue,
                            }
                        };

                        // Collect send targets while holding the lock, then drop
                        // the lock before any async .send().await to avoid blocking
                        // the dispatcher when a channel is full.
                        enum SendAction {
                            None,
                            ChatEvent(tokio::sync::mpsc::Sender<ChatStreamEvent>, ChatStreamEvent),
                        }

                        let action = {
                            let mut state = dispatch.lock().await;

                            match response {
                                // Request-response: route by message_id (oneshot, no async needed)
                                // Try top-level messageId first, then payload.messageId, then single-pending fallback
                                WebSocketResponse::Success {
                                    ref payload,
                                    ref message_id,
                                } => {
                                    let mid = message_id.as_ref().or(payload.message_id.as_ref());
                                    if let Some(mid) = mid {
                                        if let Some(tx) = state.pending_requests.remove(mid) {
                                            let _ = tx.send(response);
                                            SendAction::None
                                        } else if let Some(tx) = state.register_tools_ack.take() {
                                            let _ = tx.send(response);
                                            SendAction::None
                                        } else {
                                            SendAction::None
                                        }
                                    } else if let Some(tx) = state.register_tools_ack.take() {
                                        let _ = tx.send(response);
                                        SendAction::None
                                    } else if state.pending_requests.len() == 1 {
                                        // Legacy fallback: no messageId, single pending request
                                        let key =
                                            state.pending_requests.keys().next().cloned().unwrap();
                                        if let Some(tx) = state.pending_requests.remove(&key) {
                                            let _ = tx.send(response);
                                        }
                                        SendAction::None
                                    } else {
                                        SendAction::None
                                    }
                                }
                                WebSocketResponse::Error { ref message_id, .. } => {
                                    if let Some(mid) = message_id {
                                        if let Some(tx) = state.pending_requests.remove(mid) {
                                            let _ = tx.send(response);
                                        }
                                    } else if let Some(tx) = state.register_tools_ack.take() {
                                        let _ = tx.send(response);
                                    } else if state.pending_requests.len() == 1 {
                                        let key =
                                            state.pending_requests.keys().next().cloned().unwrap();
                                        if let Some(tx) = state.pending_requests.remove(&key) {
                                            let _ = tx.send(response);
                                        }
                                    }
                                    SendAction::None
                                }

                                // Schema change: invalidate cached schema
                                WebSocketResponse::SchemaChanged { ref payload } => {
                                    if let Some(ref cache) = state.schema_cache {
                                        cache.handle_schema_changed(
                                            &payload.collection,
                                            payload.version,
                                            &payload.primary_key_alias,
                                        );
                                    }
                                    SendAction::None
                                }

                                // Subscription: filter by collection, use try_send (non-async)
                                WebSocketResponse::MutationNotification { payload } => {
                                    state.subscription_senders.retain(|(_, tx)| !tx.is_closed());
                                    for (col, tx) in &state.subscription_senders {
                                        if *col == payload.collection {
                                            let _ = tx.try_send(payload.clone());
                                        }
                                    }
                                    SendAction::None
                                }

                                // Chat stream: clone sender, build event, send outside lock
                                WebSocketResponse::ChatStreamChunk { payload } => {
                                    if let Some(tx) = state.chat_senders.get(&payload.chat_id) {
                                        SendAction::ChatEvent(
                                            tx.clone(),
                                            ChatStreamEvent::Chunk(payload.content),
                                        )
                                    } else {
                                        SendAction::None
                                    }
                                }
                                WebSocketResponse::ChatStreamEnd { payload } => {
                                    if let Some(tx) = state.chat_senders.remove(&payload.chat_id) {
                                        SendAction::ChatEvent(
                                            tx,
                                            ChatStreamEvent::End {
                                                message_id: payload.message_id,
                                                token_usage: payload.token_usage,
                                                tool_call_history: payload.tool_call_history,
                                                execution_time_ms: payload.execution_time_ms,
                                                context_window: payload.context_window,
                                            },
                                        )
                                    } else {
                                        SendAction::None
                                    }
                                }
                                WebSocketResponse::ChatStreamError { payload } => {
                                    if let Some(tx) = state.chat_senders.remove(&payload.chat_id) {
                                        SendAction::ChatEvent(
                                            tx,
                                            ChatStreamEvent::Error(payload.into()),
                                        )
                                    } else {
                                        SendAction::None
                                    }
                                }
                                WebSocketResponse::ClientToolCall { payload } => {
                                    if let Some(tx) = state.chat_senders.get(&payload.chat_id) {
                                        SendAction::ChatEvent(
                                            tx.clone(),
                                            ChatStreamEvent::ToolCall {
                                                call_id: payload.call_id,
                                                tool_name: payload.tool_name,
                                                arguments: payload.arguments,
                                            },
                                        )
                                    } else {
                                        SendAction::None
                                    }
                                }
                            }
                        };
                        // Lock is dropped — perform async sends outside the lock
                        match action {
                            SendAction::ChatEvent(tx, event) => {
                                let _ = tx.send(event).await;
                            }
                            SendAction::None => {}
                        }
                    }
                    Some(Err(_)) | None => {
                        // Connection closed — mark as disconnected and notify all waiters
                        *writer.lock().await = None;
                        *connected.lock().await = false;

                        // Collect chat senders, then drop lock before async sends
                        let (pending, chat_senders, tools_ack) = {
                            let mut state = dispatch.lock().await;
                            let pending: Vec<_> =
                                state.pending_requests.drain().map(|(_, tx)| tx).collect();
                            let chats: Vec<_> = state.chat_senders.drain().collect();
                            let tools = state.register_tools_ack.take();
                            state.subscription_senders.clear();
                            (pending, chats, tools)
                        };

                        for tx in pending {
                            let _ = tx.send(WebSocketResponse::Error {
                                code: 0,
                                message: "Connection closed".to_string(),
                                message_id: None,
                            });
                        }
                        if let Some(tx) = tools_ack {
                            let _ = tx.send(WebSocketResponse::Error {
                                code: 0,
                                message: "Connection closed".to_string(),
                                message_id: None,
                            });
                        }
                        for (_, tx) in chat_senders {
                            let _ = tx
                                .send(ChatStreamEvent::Error(
                                    "Connection closed".to_string().into(),
                                ))
                                .await;
                        }
                        break;
                    }
                }
            }
        });
    }

    /// Generate a unique message ID for request-response correlation.
    ///
    /// Uses a process-wide monotonic counter so that two requests issued within
    /// the same clock tick can never collide (a nanosecond timestamp could, and
    /// a collision would mis-route or hang a caller).
    fn gen_message_id() -> String {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        format!("msg-{}", COUNTER.fetch_add(1, Ordering::Relaxed))
    }

    /// Helper: send a message through the writer half
    async fn ws_send(&self, msg: &impl Serialize) -> Result<()> {
        // Encode in the connection's negotiated format: msgpack binary frame when
        // the handshake acked it, otherwise JSON text. Same message shape either
        // way — the server decodes a binary frame as msgpack into the identical
        // value it would parse from JSON.
        let frame = if self.binary.load(std::sync::atomic::Ordering::Relaxed) {
            Message::Binary(
                rmp_serde::to_vec_named(msg)
                    .map_err(|e| Error::WebSocket(format!("msgpack encode failed: {}", e)))?
                    .into(),
            )
        } else {
            Message::Text(serde_json::to_string(msg)?.into())
        };
        let mut w = self.writer.lock().await;
        let write = w
            .as_mut()
            .ok_or_else(|| Error::WebSocket("Not connected".to_string()))?;
        if let Err(e) = write.send(frame).await {
            *w = None;
            *self.connected.lock().await = false;
            return Err(Error::WebSocket(format!("Send failed: {}", e)));
        }
        Ok(())
    }

    /// Register a one-shot channel for a request-response and wait for the response
    async fn send_and_wait(
        &self,
        msg: &impl Serialize,
        message_id: &str,
    ) -> Result<WebSocketResponse> {
        let (tx, rx) = tokio::sync::oneshot::channel();

        {
            let mut state = self.dispatch.lock().await;
            state.pending_requests.insert(message_id.to_string(), tx);
        }

        if let Err(e) = self.ws_send(msg).await {
            // Clean up on send failure
            let mut state = self.dispatch.lock().await;
            state.pending_requests.remove(message_id);
            return Err(e);
        }

        rx.await
            .map_err(|_| Error::WebSocket("Response channel closed".to_string()))
    }

    /// Find all records in a collection via WebSocket
    pub async fn find_all(&self, collection: &str) -> Result<Vec<Record>> {
        self.ensure_connected().await?;

        let message_id = Self::gen_message_id();

        let request = WebSocketRequest::FindAll {
            message_id: message_id.clone(),
            payload: FindAllPayload {
                collection: collection.to_string(),
            },
        };

        let response = self.send_and_wait(&request, &message_id).await?;

        match response {
            WebSocketResponse::Success { payload, .. } => {
                if let Some(arr) = payload.data.as_array() {
                    let records: Vec<Record> = arr
                        .iter()
                        .filter_map(|v| serde_json::from_value(v.clone()).ok())
                        .collect();
                    Ok(records)
                } else {
                    Ok(vec![])
                }
            }
            WebSocketResponse::Error { code, message, .. } => Err(frame_error(code, message)),
            _ => Err(Error::WebSocket("Unexpected response type".to_string())),
        }
    }

    /// Subscribe to collection changes with an optional field filter.
    ///
    /// Returns a receiver that yields `MutationNotificationPayload` events.
    pub async fn subscribe(
        &self,
        collection: &str,
        filter_field: Option<&str>,
        filter_value: Option<&str>,
    ) -> Result<tokio::sync::mpsc::Receiver<MutationNotificationPayload>> {
        self.ensure_connected().await?;

        let message_id = Self::gen_message_id();

        let request = WebSocketRequest::Subscribe {
            message_id: message_id.clone(),
            payload: SubscribePayload {
                collection: collection.to_string(),
                filter_field: filter_field.map(|s| s.to_string()),
                filter_value: filter_value.map(|s| s.to_string()),
            },
        };

        // Send subscribe request and wait for ack
        let response = self.send_and_wait(&request, &message_id).await?;
        match response {
            WebSocketResponse::Success { .. } => {}
            WebSocketResponse::Error { code, message, .. } => {
                return Err(frame_error(code, message));
            }
            _ => {
                return Err(Error::WebSocket(
                    "Unexpected response to subscribe".to_string(),
                ));
            }
        }

        // Register the subscription channel — dispatcher routes only matching collection notifications
        let (tx, rx) = tokio::sync::mpsc::channel(256);
        {
            let mut state = self.dispatch.lock().await;
            state
                .subscription_senders
                .push((collection.to_string(), tx));
        }

        Ok(rx)
    }

    /// Stop receiving mutation notifications for a collection.
    ///
    /// This is an intentional teardown: it drops the local subscription
    /// sender(s) for `collection` (so dropped receivers stop being fed) and
    /// sends a best-effort `Unsubscribe` frame to the server so it stops
    /// streaming this collection on this connection. If the socket is already
    /// gone the local teardown suffices, since the server drops all
    /// subscriptions when the connection closes. Safe to call for a collection
    /// that is not currently subscribed (no-op).
    ///
    /// A unique `messageId` is attached to the frame purely so the server's
    /// ack carries a correlation id: `Unsubscribe` registers no pending
    /// request, so the dispatcher finds no match and silently discards the ack.
    /// The id stops that unmatched ack from being misrouted to an unrelated
    /// in-flight request.
    pub async fn unsubscribe(&self, collection: &str) -> Result<()> {
        // Local teardown: drop the subscription sender(s) for this collection.
        // Dropping the sender closes the receiver the caller holds.
        {
            let mut state = self.dispatch.lock().await;
            state
                .subscription_senders
                .retain(|(name, _)| name != collection);
        }

        // Best-effort server frame. If we're not connected the local teardown
        // above is sufficient, so a send failure is not propagated as an error.
        let request = WebSocketRequest::Unsubscribe {
            message_id: Self::gen_message_id(),
            payload: UnsubscribePayload {
                collection: collection.to_string(),
            },
        };
        let _ = self.ws_send(&request).await;

        Ok(())
    }

    /// Send a chat message and receive streaming responses with client tool support.
    ///
    /// Returns a receiver that yields `ChatStreamEvent` items:
    /// - `Chunk(text)` for each token/chunk from the LLM
    /// - `ToolCall { call_id, tool_name, arguments }` when ekoDB needs a client tool executed
    /// - `End { ... }` when the stream completes
    /// - `Error(msg)` if something goes wrong
    ///
    /// When a `ToolCall` event is received, call `send_tool_result()` to return the
    /// result. ekoDB will feed the result back to the LLM and continue streaming.
    pub async fn chat_send(
        &self,
        chat_id: &str,
        message: &str,
    ) -> Result<tokio::sync::mpsc::Receiver<ChatStreamEvent>> {
        self.chat_send_with_tools(chat_id, message, None, None, None, None)
            .await
    }

    /// Send a chat message with client tool definitions.
    ///
    /// Same as `chat_send` but includes client-side tool definitions that ekoDB
    /// merges with its built-in tools when calling the LLM.
    pub async fn chat_send_with_tools(
        &self,
        chat_id: &str,
        message: &str,
        client_tools: Option<Vec<ClientToolDefinition>>,
        max_iterations: Option<u32>,
        confirm_tools: Option<Vec<String>>,
        exclude_tools: Option<Vec<String>>,
    ) -> Result<tokio::sync::mpsc::Receiver<ChatStreamEvent>> {
        self.ensure_connected().await?;

        let request = WebSocketRequest::ChatSend {
            payload: ChatSendPayload {
                chat_id: chat_id.to_string(),
                message: message.to_string(),
                bypass_ripple: None,
                client_tools,
                max_iterations,
                confirm_tools,
                exclude_tools,
            },
        };

        // Register the chat stream channel before sending so we don't miss early frames
        let (tx, rx) = tokio::sync::mpsc::channel(256);
        {
            let mut state = self.dispatch.lock().await;
            state.chat_senders.insert(chat_id.to_string(), tx);
        }

        if let Err(e) = self.ws_send(&request).await {
            // Clean up on send failure
            let mut state = self.dispatch.lock().await;
            state.chat_senders.remove(chat_id);
            return Err(e);
        }

        Ok(rx)
    }

    /// Register client-side tools for a chat session.
    ///
    /// These tools persist across messages within the session. When the LLM
    /// invokes one, ekoDB sends a `ClientToolCall` event back to the client.
    ///
    /// Note: The WS protocol for RegisterClientTools does not include a messageId
    /// field, so we use a dedicated `register_tools_ack` slot in the dispatcher
    /// instead of `pending_requests`. This means only one registration can be
    /// in-flight at a time, which is fine since tool registration is typically
    /// done once before chat starts.
    pub async fn register_client_tools(
        &self,
        chat_id: &str,
        tools: Vec<ClientToolDefinition>,
    ) -> Result<()> {
        self.ensure_connected().await?;

        let request = WebSocketRequest::RegisterClientTools {
            payload: RegisterClientToolsPayload {
                chat_id: chat_id.to_string(),
                tools,
            },
        };

        let (tx, rx_ack) = tokio::sync::oneshot::channel();
        {
            let mut state = self.dispatch.lock().await;
            state.register_tools_ack = Some(tx);
        }

        if let Err(e) = self.ws_send(&request).await {
            let mut state = self.dispatch.lock().await;
            state.register_tools_ack = None;
            return Err(e);
        }

        let response = rx_ack
            .await
            .map_err(|_| Error::WebSocket("Response channel closed".to_string()))?;

        match response {
            WebSocketResponse::Success { .. } => Ok(()),
            WebSocketResponse::Error { code, message, .. } => Err(frame_error(code, message)),
            _ => Err(Error::WebSocket(
                "Unexpected response to register_client_tools".to_string(),
            )),
        }
    }

    /// Cancel an in-flight chat stream by chat_id. Fires the
    /// server-side cancellation token, which aborts the LLM HTTP
    /// call AND skips persisting the assistant message. Use this
    /// instead of just dropping the receiver — pre-fix, dropping
    /// only halted chunk delivery; the LLM kept generating
    /// server-side and the assistant turn still landed in storage.
    ///
    /// Connection: requires an active WS. If the client isn't
    /// connected, this auto-reconnects via `ensure_connected()`
    /// (matching every other WS-RPC method on this client).
    /// Once delivered to the server, the cancel itself is a
    /// no-op when no in-flight stream matches `chat_id` —
    /// callers can fire it speculatively without checking.
    pub async fn cancel_chat(&self, chat_id: &str) -> Result<()> {
        self.ensure_connected().await?;
        let request = WebSocketRequest::CancelChat {
            payload: CancelChatPayload {
                chat_id: chat_id.to_string(),
            },
        };
        self.ws_send(&request).await
    }

    /// Send the result of a client-side tool execution back to ekoDB.
    ///
    /// Call this after receiving a `ChatStreamEvent::ToolCall` event.
    /// ekoDB will feed the result back to the LLM and continue the conversation.
    pub async fn send_tool_result(
        &self,
        chat_id: &str,
        call_id: &str,
        success: bool,
        result: Option<Value>,
        error: Option<String>,
    ) -> Result<()> {
        // Only locks the writer — dispatcher keeps running
        let request = WebSocketRequest::ClientToolResult {
            payload: ClientToolResultPayload {
                chat_id: chat_id.to_string(),
                call_id: call_id.to_string(),
                success,
                result,
                error,
            },
        };

        self.ws_send(&request).await
    }

    /// Stateless raw LLM completion via WebSocket.
    ///
    /// Sends a `RawComplete` message and waits for the `Success` response.
    /// Preferred over HTTP for deployed instances: the persistent WSS connection
    /// is already authenticated and won't be killed by reverse proxy timeouts.
    pub async fn raw_completion(
        &self,
        request: &crate::chat::RawCompletionRequest,
    ) -> Result<crate::chat::RawCompletionResponse> {
        self.ensure_connected().await?;

        let message_id = Self::gen_message_id();

        let ws_request = WebSocketRequest::RawComplete {
            message_id: message_id.clone(),
            payload: RawCompletePayload {
                system_prompt: request.system_prompt.clone(),
                message: request.message.clone(),
                provider: request.provider.clone(),
                model: request.model.clone(),
                max_tokens: request.max_tokens,
            },
        };

        let response = self.send_and_wait(&ws_request, &message_id).await?;

        match response {
            WebSocketResponse::Success { payload, .. } => {
                let content = payload
                    .data
                    .get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                Ok(crate::chat::RawCompletionResponse { content })
            }
            WebSocketResponse::Error { code, message, .. } => Err(frame_error(code, message)),
            _ => Err(Error::WebSocket(
                "Unexpected response to RawComplete".to_string(),
            )),
        }
    }

    /// Close the WebSocket connection with a proper close frame.
    pub async fn close(&self) -> Result<()> {
        if let Some(writer) = self.writer.lock().await.as_mut() {
            // Send a close frame before dropping
            let _ = writer.close().await;
        }
        *self.writer.lock().await = None;
        *self.connected.lock().await = false;

        // Clean up dispatch state
        let mut state = self.dispatch.lock().await;
        state.pending_requests.clear();
        state.subscription_senders.clear();
        state.chat_senders.clear();

        Ok(())
    }

    /// Attach a schema cache for automatic invalidation on SchemaChanged events.
    pub async fn set_schema_cache(&self, cache: std::sync::Arc<crate::schema_cache::SchemaCache>) {
        let mut state = self.dispatch.lock().await;
        state.schema_cache = Some(cache);
    }

    // =========================================================================
    // WS CRUD Methods — Full Parity with Server
    // =========================================================================

    /// Helper: send a typed WS request as raw JSON and wait for response.
    /// Attaches messageId at the top level for concurrent correlation.
    /// Send a typed CRUD request as raw JSON and return the data from the response.
    pub async fn send_crud(&self, msg_type: &str, payload: Value) -> Result<Value> {
        self.ensure_connected().await?;
        let message_id = Self::gen_message_id();

        let request = serde_json::json!({
            "type": msg_type,
            "messageId": message_id,
            "payload": payload,
        });

        // Use raw JSON send (not typed enum) for flexibility
        let response = self.send_and_wait(&request, &message_id).await?;

        match response {
            WebSocketResponse::Success { payload, .. } => Ok(payload.data),
            WebSocketResponse::Error { code, message, .. } => Err(frame_error(code, message)),
            _ => Err(Error::WebSocket("Unexpected response type".to_string())),
        }
    }

    /// Insert a single record into a collection via WebSocket.
    pub async fn insert(
        &self,
        collection: &str,
        record: Value,
        bypass_ripple: Option<bool>,
    ) -> Result<Value> {
        let mut payload = serde_json::json!({
            "collection": collection,
            "record": record,
        });
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("Insert", payload).await
    }

    /// Query records from a collection via WebSocket.
    pub async fn query(
        &self,
        collection: &str,
        filter: Option<Value>,
        sort: Option<Value>,
        limit: Option<u64>,
        skip: Option<u64>,
    ) -> Result<Vec<Value>> {
        let mut payload = serde_json::json!({"collection": collection});
        if let Some(f) = filter {
            payload["filter"] = f;
        }
        if let Some(s) = sort {
            payload["sort"] = s;
        }
        if let Some(l) = limit {
            payload["limit"] = serde_json::json!(l);
        }
        if let Some(s) = skip {
            payload["skip"] = serde_json::json!(s);
        }
        let data = self.send_crud("Query", payload).await?;
        Ok(data.as_array().cloned().unwrap_or_default())
    }

    /// Find a record by ID via WebSocket.
    pub async fn find_by_id(&self, collection: &str, id: &str) -> Result<Value> {
        self.send_crud(
            "FindById",
            serde_json::json!({"collection": collection, "id": id}),
        )
        .await
    }

    /// Update a record by ID via WebSocket.
    pub async fn update(
        &self,
        collection: &str,
        id: &str,
        record: Value,
        bypass_ripple: Option<bool>,
    ) -> Result<Value> {
        let mut payload = serde_json::json!({
            "collection": collection,
            "id": id,
            "record": record,
        });
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("Update", payload).await
    }

    /// Delete a record by ID via WebSocket.
    pub async fn delete(
        &self,
        collection: &str,
        id: &str,
        bypass_ripple: Option<bool>,
    ) -> Result<()> {
        let mut payload = serde_json::json!({"collection": collection, "id": id});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("Delete", payload).await?;
        Ok(())
    }

    /// Batch insert multiple records via WebSocket.
    pub async fn batch_insert(
        &self,
        collection: &str,
        records: Vec<Value>,
        bypass_ripple: Option<bool>,
    ) -> Result<Value> {
        let mut payload = serde_json::json!({
            "collection": collection,
            "records": records,
        });
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("BatchInsert", payload).await
    }

    /// Batch update multiple records via WebSocket.
    /// Each update is a tuple of (id, record_data).
    pub async fn batch_update(
        &self,
        collection: &str,
        updates: Vec<(String, Value)>,
        bypass_ripple: Option<bool>,
    ) -> Result<Value> {
        let updates_json: Vec<Value> = updates
            .into_iter()
            .map(|(id, data)| serde_json::json!([id, data]))
            .collect();
        let mut payload = serde_json::json!({
            "collection": collection,
            "updates": updates_json,
        });
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("BatchUpdate", payload).await
    }

    /// Batch delete multiple records by IDs via WebSocket.
    pub async fn batch_delete(
        &self,
        collection: &str,
        ids: Vec<String>,
        bypass_ripple: Option<bool>,
    ) -> Result<()> {
        let mut payload = serde_json::json!({"collection": collection, "ids": ids});
        if let Some(br) = bypass_ripple {
            payload["bypass_ripple"] = serde_json::json!(br);
        }
        self.send_crud("BatchDelete", payload).await?;
        Ok(())
    }

    /// Full-text search via WebSocket.
    pub async fn text_search(
        &self,
        collection: &str,
        query: &str,
        fields: Option<Vec<String>>,
        limit: Option<u64>,
    ) -> Result<Vec<Value>> {
        // The server names the field list `search_fields` (#414), and its options require
        // `language`, so they carry the server's own default.
        let mut options = serde_json::Map::new();
        if let Some(f) = fields {
            options.insert("search_fields".to_string(), serde_json::json!(f));
        }
        if let Some(l) = limit {
            options.insert("limit".to_string(), serde_json::json!(l));
        }
        if !options.is_empty() {
            options.insert(
                "language".to_string(),
                serde_json::json!(TEXT_SEARCH_LANGUAGE),
            );
        }
        let payload = serde_json::json!({
            "collection": collection,
            "query": query,
            "options": if options.is_empty() { Value::Null } else { Value::Object(options) },
        });
        let data = self.send_crud("TextSearch", payload).await?;
        Ok(data.as_array().cloned().unwrap_or_default())
    }

    /// Get distinct values for a field via WebSocket.
    pub async fn distinct_values(
        &self,
        collection: &str,
        field: &str,
        filter: Option<Value>,
    ) -> Result<Value> {
        let mut payload = serde_json::json!({"collection": collection, "field": field});
        if let Some(f) = filter {
            payload["filter"] = f;
        }
        self.send_crud("DistinctValues", payload).await
    }

    /// Apply an atomic field action to a record via WebSocket.
    pub async fn update_with_action(
        &self,
        collection: &str,
        id: &str,
        action: &str,
        field: &str,
        value: Option<Value>,
    ) -> Result<Value> {
        let mut payload = serde_json::json!({
            "collection": collection,
            "id": id,
            "action": action,
            "field": field,
        });
        if let Some(v) = value {
            payload["value"] = v;
        }
        self.send_crud("UpdateWithAction", payload).await
    }

    /// Create a new collection with optional schema via WebSocket.
    ///
    /// Each field's `field_type` is sent in the server's exact case whatever
    /// case `schema` uses; an unknown name fails with
    /// [`crate::Error::Validation`] before anything is sent.
    pub async fn create_collection(&self, name: &str, schema: Option<Value>) -> Result<()> {
        // With no schema, an empty one: a schema always has a `fields` object (#415).
        let schema = match schema {
            Some(schema) => crate::schema::canonical_schema_value(&schema)?,
            None => serde_json::json!({ "fields": {} }),
        };
        let payload = serde_json::json!({
            "name": name,
            "schema": schema,
        });
        self.send_crud("CreateCollection", payload).await?;
        Ok(())
    }

    /// List all collections via WebSocket.
    pub async fn list_collections(&self) -> Result<Vec<String>> {
        let data = self
            .send_crud("GetCollections", serde_json::json!({}))
            .await?;
        Ok(data
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(|s| s.to_string()))
                    .collect()
            })
            .unwrap_or_default())
    }

    /// Delete a collection via WebSocket.
    pub async fn delete_collection(&self, name: &str) -> Result<()> {
        self.send_crud("DeleteCollection", serde_json::json!({"name": name}))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::frame_error;

    #[test]
    fn frame_error_maps_a_server_status_to_api() {
        match frame_error(401, "denied".to_string()) {
            crate::Error::Api { code, message } => {
                assert_eq!(code, 401);
                assert_eq!(message, "denied");
            }
            other => panic!("expected Error::Api, got {other:?}"),
        }
    }

    #[test]
    fn frame_error_maps_the_client_connection_loss_code_to_connection() {
        // Code 0 is what the client sends its own waiters when the socket
        // drops; it is not a status the server answered with.
        match frame_error(0, "Connection closed".to_string()) {
            crate::Error::Connection(message) => assert_eq!(message, "Connection closed"),
            other => panic!("expected Error::Connection, got {other:?}"),
        }
    }

    use super::*;

    // The deployment classifies a provider failure on a stream error
    // (`error_kind`, `provider`, `provider_status`, `retry_after_secs`). The
    // event carries every field so a consumer can act on it without
    // string-matching; a plain error stays a plain error.
    #[test]
    fn chat_stream_error_carries_the_provider_failure_classification() {
        let payload: ChatStreamErrorPayload = serde_json::from_str(
            r#"{"chat_id":"c1","error":"OpenAI API error 429 Too Many Requests",
                "error_kind":"provider_rate_limited","provider":"openai",
                "provider_status":429,"retry_after_secs":7}"#,
        )
        .unwrap();
        let err = ChatStreamError::from(payload);
        assert_eq!(err.message, "OpenAI API error 429 Too Many Requests");
        assert_eq!(err.error_kind.as_deref(), Some("provider_rate_limited"));
        assert_eq!(err.provider.as_deref(), Some("openai"));
        assert_eq!(err.provider_status, Some(429));
        assert_eq!(err.retry_after_secs, Some(7));
        assert!(err.is_provider_failure());
        assert_eq!(err.to_string(), "OpenAI API error 429 Too Many Requests");
    }

    #[test]
    fn chat_stream_error_from_an_sse_event_reads_the_same_fields() {
        let event = serde_json::json!({
            "error": "OpenAI API error: Incorrect API key provided",
            "error_kind": "provider_auth_failed",
            "provider": "openai",
            "provider_status": 401
        });
        let err = ChatStreamError::from_event(&event).expect("an error event");
        assert_eq!(err.error_kind.as_deref(), Some("provider_auth_failed"));
        assert_eq!(err.provider_status, Some(401));
        assert_eq!(err.retry_after_secs, None);
        assert!(ChatStreamError::from_event(&serde_json::json!({"token": "hi"})).is_none());
    }

    // A frame the server names `error` is an error whatever its payload calls
    // the message; the key-gated form still says "not an error" for a frame
    // without `error`, so a token frame is never mistaken for one.
    #[test]
    fn a_frame_named_error_is_an_error_whatever_its_payload_calls_the_message() {
        let err = ChatStreamError::from_error_event(&serde_json::json!({"message": "boom"}));
        assert_eq!(err.message, "boom");
        assert!(!err.is_provider_failure());
        let err = ChatStreamError::from_error_event(
            &serde_json::json!({"error": "x", "error_kind": "provider_billing", "provider": "anthropic"}),
        );
        assert_eq!(err.error_kind.as_deref(), Some("provider_billing"));
        assert!(err.is_provider_failure());
        assert_eq!(
            ChatStreamError::from_error_event(&serde_json::json!({})).message,
            "Unknown error"
        );
        assert!(ChatStreamError::from_event(&serde_json::json!({"message": "boom"})).is_none());
    }

    // A default-named frame whose `error` is an object is still an error
    // frame: the key is what makes it one, and the text falls back.
    #[test]
    fn a_structured_error_value_is_still_an_error_frame() {
        let err = ChatStreamError::from_event(
            &serde_json::json!({"error": {"code": "upstream_down"}, "error_kind": "provider_unavailable", "provider": "openai"}),
        )
        .expect("an error key makes an error frame");
        assert_eq!(err.message, "Unknown error");
        assert_eq!(err.error_kind.as_deref(), Some("provider_unavailable"));
        assert!(err.is_provider_failure());
        // `null` is absence, as is no key at all.
        assert!(ChatStreamError::from_event(&serde_json::json!({"error": null})).is_none());
        assert!(ChatStreamError::from_event(&serde_json::json!({"token": "x"})).is_none());
    }

    // The payload used to be the bare `String`; everything that read it as
    // text still compiles and means the same thing.
    #[test]
    fn a_chat_stream_error_reads_like_the_string_it_replaced() {
        let err = ChatStreamError::from("Model unavailable".to_string());
        assert_eq!(err.to_string(), "Model unavailable");
        assert_eq!(err, "Model unavailable");
        assert_eq!(err, *"Model unavailable");
        assert_eq!(err, "Model unavailable".to_string());
        assert!(err.contains("unavailable"));
        assert_eq!(err.len(), "Model unavailable".len());
        assert_eq!(err.as_ref(), "Model unavailable");
        let boxed: Box<dyn std::error::Error> = err.clone().into();
        assert_eq!(boxed.to_string(), "Model unavailable");
        let text: String = err.into();
        assert_eq!(text, "Model unavailable");
    }

    // The WebSocket route tolerates what the SSE route tolerates: a structured
    // `error` value, a `message` instead of `error`, and empty strings, which
    // count as absent — the text is always non-empty, never a blank.
    #[test]
    fn a_websocket_error_payload_is_read_like_an_sse_frame() {
        let structured: ChatStreamErrorPayload = serde_json::from_str(
            r#"{"chat_id":"c1","error":{"code":"upstream_down"},"error_kind":"provider_unavailable","provider":"gemini"}"#,
        )
        .expect("a structured error still deserializes");
        let err = ChatStreamError::from(structured);
        assert_eq!(err.message, "Unknown error");
        assert_eq!(err.error_kind.as_deref(), Some("provider_unavailable"));
        assert!(err.is_provider_failure());

        let by_message: ChatStreamErrorPayload =
            serde_json::from_str(r#"{"chat_id":"c1","message":"boom"}"#).expect("message-only");
        assert_eq!(ChatStreamError::from(by_message).message, "boom");

        let blank: ChatStreamErrorPayload =
            serde_json::from_str(r#"{"chat_id":"c1","error":"","message":""}"#).expect("blank");
        assert_eq!(ChatStreamError::from(blank).message, "Unknown error");
    }

    #[test]
    fn empty_error_text_counts_as_absent_on_every_path() {
        let event = ChatStreamError::from_event(&serde_json::json!({"error": "", "message": ""}))
            .expect("an error key is still an error frame");
        assert_eq!(event.message, "Unknown error");
        assert_eq!(
            ChatStreamError::from_event(&serde_json::json!({"error": "", "message": "boom"}))
                .unwrap()
                .message,
            "boom"
        );
        assert_eq!(
            ChatStreamError::from_error_event(&serde_json::json!({"error": "", "message": ""}))
                .message,
            "Unknown error"
        );
        assert_eq!(
            ChatStreamError::from_error_event(&serde_json::json!({"error": "", "message": "boom"}))
                .message,
            "boom"
        );
    }

    #[test]
    fn a_plain_chat_stream_error_stays_bare() {
        let payload: ChatStreamErrorPayload =
            serde_json::from_str(r#"{"chat_id":"c1","error":"Model unavailable"}"#).unwrap();
        let err = ChatStreamError::from(payload);
        assert_eq!(err.message, "Model unavailable");
        assert_eq!(err.error_kind, None);
        assert!(!err.is_provider_failure());
        // A message alone still builds one, for transport failures.
        let transport = ChatStreamError::from("Connection closed".to_string());
        assert_eq!(transport.to_string(), "Connection closed");
        assert!(!transport.is_provider_failure());
    }

    // When the connection negotiates msgpack, the server sends responses as
    // MessagePack maps `{type, payload, messageId}` and the dispatcher decodes
    // them via `rmp_serde::from_slice::<WebSocketResponse>`. Prove the
    // internally-tagged enum + nested payload survive the msgpack round-trip
    // (the JSON text path is already exercised by the other tests). This decodes
    // both the canonical `WebSocketResponse` encoding and the server's
    // hand-built envelope shape.
    #[test]
    fn websocket_response_decodes_from_msgpack() {
        // 1) Canonical round-trip of a Success response.
        let resp = WebSocketResponse::Success {
            payload: ResponsePayload {
                data: serde_json::json!({ "data": "hello" }),
                message_id: None,
            },
            message_id: Some("m1".to_string()),
        };
        let bytes = rmp_serde::to_vec_named(&resp).expect("encode");
        match rmp_serde::from_slice::<WebSocketResponse>(&bytes).expect("decode") {
            WebSocketResponse::Success {
                payload,
                message_id,
            } => {
                assert_eq!(payload.data, serde_json::json!({ "data": "hello" }));
                assert_eq!(message_id.as_deref(), Some("m1"));
            }
            other => panic!("expected Success, got {other:?}"),
        }

        // 2) The server's hand-built envelope shape (a serde_json::Value encoded
        // with to_vec_named, exactly as `serialize_ws_response` does on the
        // server) must decode the same way.
        let server_envelope = serde_json::json!({
            "type": "Error",
            "code": 404,
            "message": "not found",
            "messageId": "m2",
        });
        let bytes = rmp_serde::to_vec_named(&server_envelope).expect("encode envelope");
        match rmp_serde::from_slice::<WebSocketResponse>(&bytes).expect("decode envelope") {
            WebSocketResponse::Error {
                code,
                message,
                message_id,
            } => {
                assert_eq!(code, 404);
                assert_eq!(message, "not found");
                assert_eq!(message_id.as_deref(), Some("m2"));
            }
            other => panic!("expected Error, got {other:?}"),
        }
    }

    #[test]
    fn chat_stream_end_payload_with_context_window() {
        let json_str = r#"{
            "chat_id": "chat-1",
            "message_id": "msg-1",
            "execution_time_ms": 250,
            "context_window": 128000
        }"#;
        let payload: ChatStreamEndPayload = serde_json::from_str(json_str).unwrap();
        assert_eq!(payload.context_window, Some(128000));
        assert_eq!(payload.message_id, "msg-1");
        assert_eq!(payload.execution_time_ms, 250);
    }

    #[test]
    fn chat_stream_end_payload_without_context_window() {
        let json_str = r#"{
            "chat_id": "chat-2",
            "message_id": "msg-2",
            "execution_time_ms": 100
        }"#;
        let payload: ChatStreamEndPayload = serde_json::from_str(json_str).unwrap();
        assert_eq!(payload.context_window, None);
    }

    #[test]
    fn chat_stream_end_payload_serializes_without_context_window() {
        let payload = ChatStreamEndPayload {
            chat_id: "c1".into(),
            message_id: "m1".into(),
            token_usage: None,
            tool_call_history: None,
            execution_time_ms: 100,
            context_window: None,
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert!(json.get("context_window").is_none());
    }

    #[test]
    fn chat_stream_end_payload_serializes_with_context_window() {
        let payload = ChatStreamEndPayload {
            chat_id: "c1".into(),
            message_id: "m1".into(),
            token_usage: None,
            tool_call_history: None,
            execution_time_ms: 100,
            context_window: Some(200000),
        };
        let json = serde_json::to_value(&payload).unwrap();
        assert_eq!(json["context_window"], 200000);
    }

    #[test]
    fn chat_stream_event_end_carries_context_window() {
        let event = ChatStreamEvent::End {
            message_id: "m1".into(),
            token_usage: None,
            tool_call_history: None,
            execution_time_ms: 50,
            context_window: Some(128000),
        };
        match event {
            ChatStreamEvent::End { context_window, .. } => {
                assert_eq!(context_window, Some(128000));
            }
            _ => panic!("expected End variant"),
        }
    }

    #[test]
    fn cancel_chat_request_serializes_with_expected_shape() {
        // Wire-format guard for the server-side cancel path.
        // The ekoDB server matches on the literal `type` tag
        // `"CancelChat"` and the nested `payload.chat_id` field —
        // any rename here silently breaks cancellation across the
        // version boundary, so pin the JSON shape in a test rather
        // than relying on serde defaults staying stable.
        let req = WebSocketRequest::CancelChat {
            payload: CancelChatPayload {
                chat_id: "chat-xyz".into(),
            },
        };
        let v = serde_json::to_value(&req).expect("serialize");
        assert_eq!(v["type"], "CancelChat", "request tag must be CancelChat");
        assert_eq!(
            v["payload"]["chat_id"], "chat-xyz",
            "payload.chat_id must round-trip"
        );
        // Payload should carry exactly chat_id and nothing else
        // — adding fields here would force a wire-compat shim on
        // older servers, so guard it.
        let payload_obj = v["payload"].as_object().expect("payload must be an object");
        assert_eq!(payload_obj.len(), 1, "payload should have only chat_id");
    }

    #[test]
    fn cancel_chat_payload_deserializes_from_wire() {
        // Inverse of the serialization test: a server- or
        // peer-emitted CancelChat must deserialize back into our
        // typed enum without a `serde(other)` fallback.
        let json_str = r#"{"type":"CancelChat","payload":{"chat_id":"abc"}}"#;
        let req: WebSocketRequest = serde_json::from_str(json_str).expect("deserialize");
        match req {
            WebSocketRequest::CancelChat { payload } => {
                assert_eq!(payload.chat_id, "abc");
            }
            other => panic!("expected CancelChat, got {other:?}"),
        }
    }

    #[test]
    fn unsubscribe_request_serializes_with_expected_shape() {
        // Wire-format guard for the server-side unsubscribe path. The ekoDB
        // server (and the TypeScript + Go clients this mirrors) match on the
        // literal `type` tag `"Unsubscribe"`, a top-level `messageId`, and the
        // nested `payload.collection` field. Pin the JSON shape so a rename
        // can't silently break unsubscribe across the version boundary.
        let req = WebSocketRequest::Unsubscribe {
            message_id: "msg-unsub-1".into(),
            payload: UnsubscribePayload {
                collection: "orders".into(),
            },
        };
        let v = serde_json::to_value(&req).expect("serialize");
        assert_eq!(v["type"], "Unsubscribe", "request tag must be Unsubscribe");
        assert_eq!(
            v["messageId"], "msg-unsub-1",
            "messageId must be serialized at the top level"
        );
        assert_eq!(
            v["payload"]["collection"], "orders",
            "payload.collection must round-trip"
        );
        // Payload should carry exactly the collection and nothing else.
        let payload_obj = v["payload"].as_object().expect("payload must be an object");
        assert_eq!(payload_obj.len(), 1, "payload should have only collection");
    }

    #[test]
    fn unsubscribe_request_deserializes_from_wire() {
        let json_str =
            r#"{"type":"Unsubscribe","messageId":"m1","payload":{"collection":"orders"}}"#;
        let req: WebSocketRequest = serde_json::from_str(json_str).expect("deserialize");
        match req {
            WebSocketRequest::Unsubscribe {
                message_id,
                payload,
            } => {
                assert_eq!(message_id, "m1");
                assert_eq!(payload.collection, "orders");
            }
            other => panic!("expected Unsubscribe, got {other:?}"),
        }
    }

    #[test]
    fn websocket_response_chat_stream_end_deserializes() {
        let json_str = r#"{
            "type": "ChatStreamEnd",
            "payload": {
                "chat_id": "chat-1",
                "message_id": "msg-1",
                "execution_time_ms": 300,
                "context_window": 128000,
                "token_usage": {"prompt_tokens": 100, "completion_tokens": 50}
            }
        }"#;
        let msg: WebSocketResponse = serde_json::from_str(json_str).unwrap();
        match msg {
            WebSocketResponse::ChatStreamEnd { payload } => {
                assert_eq!(payload.context_window, Some(128000));
                assert_eq!(payload.message_id, "msg-1");
                assert!(payload.token_usage.is_some());
            }
            _ => panic!("expected ChatStreamEnd"),
        }
    }
}
