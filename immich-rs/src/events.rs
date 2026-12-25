//! Real-time event streaming via Socket.IO.
//!
//! Provides real-time notifications for upload completions, asset deletions,
//! facial recognition updates, and server configuration changes.
//!
//! Activated with the `socketio` Cargo feature on native targets.

use std::pin::Pin;
use std::task::{Context, Poll};

use futures_core::Stream;
use futures_util::FutureExt;
use reqwest::Url;
use reqwest::header::{AUTHORIZATION, HeaderValue};
use rust_socketio::asynchronous::{Client as SocketIoClient, ClientBuilder};
use rust_socketio::{Event, Payload, TransportType};
use tokio::runtime::Handle;
use tokio::sync::mpsc;

use crate::client::{Auth, ImmichClient};
use crate::error::{Error, Result};

/// Strongly typed Immich real-time event.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ServerEvent {
    /// An asset was successfully uploaded and registered.
    UploadSuccess(serde_json::Value),
    /// An asset was deleted.
    AssetDelete(serde_json::Value),
    /// An asset was moved to trash.
    AssetTrash(serde_json::Value),
    /// A person's facial thumbnail or metadata was updated.
    PersonThumbnail(serde_json::Value),
    /// Server version update notification.
    ServerVersion(serde_json::Value),
    /// Server configuration change notification. Immich sends no data with it: the value is `null`.
    ConfigUpdate(serde_json::Value),
    /// Any other custom or future event emitted by Immich.
    Other {
        /// Name of the Socket.IO event.
        event: String,
        /// Raw JSON payload received with the event.
        payload: serde_json::Value,
    },
}

/// Active subscription to real-time Immich events.
///
/// Implements [`futures_core::Stream`] so it can be consumed with `StreamExt::next`
/// or directly via [`Self::next_event`].
///
/// Dropping it closes the connection in the background, as [`Self::disconnect`] does.
pub struct EventSubscription {
    client: Option<SocketIoClient>,
    /// Lets `drop` close the connection even outside an async context.
    runtime: Handle,
    receiver: mpsc::UnboundedReceiver<ServerEvent>,
}

impl std::fmt::Debug for EventSubscription {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EventSubscription").finish_non_exhaustive()
    }
}

impl EventSubscription {
    /// Creates an in-memory `EventSubscription` backed by an `mpsc` receiver (used internally and in tests).
    #[cfg(test)]
    pub(crate) fn from_receiver(receiver: mpsc::UnboundedReceiver<ServerEvent>) -> Self {
        Self {
            client: None,
            runtime: Handle::current(),
            receiver,
        }
    }

    /// Waits for and receives the next real-time event from the server.
    ///
    /// Returns `None` once the server has disconnected the client and every event received before that has been
    /// returned. Immich does this right after the connection when it refuses the credentials. After a network
    /// drop, the client reconnects by itself and this method keeps waiting.
    ///
    /// After `None`, fix the credentials before subscribing again instead of retrying in a loop: the refused
    /// connection stays open until the server closes it, because the Socket.IO library has no way to do so.
    pub async fn next_event(&mut self) -> Option<ServerEvent> {
        self.receiver.recv().await
    }

    /// Explicitly disconnects the Socket.IO event stream. Does nothing if the server has already ended it.
    ///
    /// While the client is reconnecting after a network drop, this may fail, and dropping the subscription cannot
    /// act at once either: the client disconnects for good when it reaches the server, or gives up after its current
    /// series of 100 attempts.
    ///
    /// # Errors
    ///
    /// Returns [`Error::SocketIo`] if the disconnection handshake fails.
    pub async fn disconnect(mut self) -> Result<()> {
        // Closed first: the `Connect` callback of `subscribe_events` relies on it.
        self.receiver.close();
        let Some(client) = self.client.clone() else {
            return Ok(());
        };
        let result = client.disconnect().await;
        // Only taken now, so that `drop` still disconnects if this future is cancelled.
        self.client = None;
        match result {
            // No sender left means that the server ended the stream: the library then refuses to disconnect.
            Err(e) if self.receiver.sender_strong_count() > 0 => Err(Error::SocketIo(format!(
                "failed to disconnect Socket.IO client: {}",
                with_causes(&e)
            ))),
            _ => Ok(()),
        }
    }
}

impl Drop for EventSubscription {
    fn drop(&mut self) {
        self.receiver.close();
        if let Some(client) = self.client.take() {
            self.runtime.spawn(async move {
                let _ = client.disconnect().await;
            });
        }
    }
}

/// Formats an error with its causes, which `rust_socketio` leaves out: it displays all of them as `EngineIO Error`.
fn with_causes(error: &dyn std::error::Error) -> String {
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        let text = cause.to_string();
        // Most errors of the chain already display their own cause.
        if !message.contains(&text) {
            message.push_str(": ");
            message.push_str(&text);
        }
        source = cause.source();
    }
    message
}

impl Stream for EventSubscription {
    type Item = ServerEvent;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        self.receiver.poll_recv(cx)
    }
}

pub(crate) fn payload_to_json(payload: Payload) -> serde_json::Value {
    match payload {
        Payload::Text(mut vals) => {
            if vals.len() == 1 {
                vals.remove(0)
            } else {
                serde_json::Value::Array(vals)
            }
        }
        Payload::Binary(b) => serde_json::json!({ "binary_len": b.len() }),
        #[allow(deprecated)]
        Payload::String(s) => serde_json::from_str(&s).unwrap_or(serde_json::Value::String(s)),
    }
}

/// Maps a raw `rust_socketio` [`Event`] and [`Payload`] into a [`ServerEvent`],
/// ignoring internal Socket.IO lifecycle events (`Connect`, `Close`, `Error`).
#[must_use]
pub(crate) fn map_socket_event(event: Event, payload: Payload) -> Option<ServerEvent> {
    let (event_name, val) = match (event, payload_to_json(payload)) {
        (Event::Connect | Event::Close | Event::Error, _) => return None,
        // rust_socketio reports an event sent without data, like `on_config_update`, as a `message` holding its name.
        // A real `message` event holding one string looks the same; Immich has none.
        (Event::Message, serde_json::Value::String(name)) => (name, serde_json::Value::Null),
        (Event::Message, val) => ("message".to_string(), val),
        (Event::Custom(name), val) => (name, val),
    };

    let mapped = match event_name.as_str() {
        "on_upload_success" => ServerEvent::UploadSuccess(val),
        "on_asset_delete" => ServerEvent::AssetDelete(val),
        "on_asset_trash" => ServerEvent::AssetTrash(val),
        "on_person_thumbnail" => ServerEvent::PersonThumbnail(val),
        "on_server_version" => ServerEvent::ServerVersion(val),
        "on_config_update" => ServerEvent::ConfigUpdate(val),
        _ => ServerEvent::Other {
            event: event_name,
            payload: val,
        },
    };
    Some(mapped)
}

/// Returns the Socket.IO endpoint of an instance: its normalized base URL, without credentials, plus `socket.io/`.
pub(crate) fn socket_url(base_url: &Url) -> Result<Url> {
    Ok(crate::utils::without_userinfo(base_url).join("socket.io/")?)
}

/// Builds the HTTP headers of the opening request, with the same precedence as API requests: the client's
/// API key or token, then the credentials of the base URL, then the default headers.
#[must_use]
pub(crate) fn build_opening_headers(client: &ImmichClient) -> Vec<(String, HeaderValue)> {
    let mut headers = client.inner.default_headers.clone();
    // reqwest turns the credentials of a URL into a `Basic` header.
    if let Ok(mut request) = client.http_client().get(client.base_url().clone()).build()
        && let Some(basic) = request.headers_mut().remove(AUTHORIZATION)
    {
        headers.insert(AUTHORIZATION, basic);
    }
    match client.inner.auth.load().as_ref() {
        Auth::ApiKey(key) => {
            headers.insert("x-api-key", key.clone());
        }
        Auth::Bearer(token) => {
            headers.insert(AUTHORIZATION, token.clone());
        }
        Auth::None => {}
    }
    // Only the first value of a repeated header is kept, as reqwest does with default headers.
    headers
        .keys()
        .map(|name| (name.to_string(), headers[name].clone()))
        .collect()
}

impl ImmichClient {
    /// Subscribes to Immich real-time events over Socket.IO.
    ///
    /// Connects over WebSocket to `socket.io/` under the client's base URL, and delivers both known events and
    /// unknown server events (`ServerEvent::Other`). The opening request carries the client's credentials, the
    /// credentials of the base URL and the default headers.
    ///
    /// The client's TLS settings apply too, with these limits, as events always go through `native-tls`:
    /// - CA certificates must come from `add_root_certificate_pem`, `add_root_certificate_der` or
    ///   `add_root_certificate_from_file`, not from `add_root_certificate`;
    /// - the client identity must come from `client_identity_pem`, `client_identity_pem_bundle` or
    ///   `client_identity_from_files`, not from `client_identity`, and its private key must be unencrypted
    ///   `PKCS#8` PEM (`-----BEGIN PRIVATE KEY-----`);
    /// - on iOS, any custom TLS setting is refused.
    ///
    /// At `TRACE` level, the logs of the underlying WebSocket library include the request headers, API key included.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if the TLS settings are outside these limits or if a header value is not
    /// visible ASCII text, and [`Error::SocketIo`] if connecting to the Socket.IO endpoint fails.
    pub async fn subscribe_events(&self) -> Result<EventSubscription> {
        let (tx, rx) = mpsc::unbounded_channel();

        let mut builder = ClientBuilder::new(socket_url(self.base_url())?)
            .transport_type(TransportType::Websocket)
            // 100 delays of 7.5 s at most stay under 15 minutes, when the library drops them; a new series follows.
            .max_reconnect_attempts(100);

        if let Some(connector) = self.inner.socket_tls.clone().map_err(Error::Validation)? {
            builder = builder.tls_config(connector);
        }

        for (name, value) in build_opening_headers(self) {
            let value = value.to_str().map_err(|_| {
                Error::Validation(format!(
                    "live events cannot send the header `{name}`: its value is not visible ASCII text"
                ))
            })?;
            builder = builder.opening_header(name, value);
        }

        let events = tx.downgrade();
        builder = builder.on_any(move |event: Event, payload: Payload, _| {
            if let (Some(tx), Some(mapped)) = (events.upgrade(), map_socket_event(event, payload)) {
                let _ = tx.send(mapped);
            }
            std::future::ready(()).boxed()
        });

        // rust_socketio forgets a disconnection when the server accepts the client after it (a late reply, or a
        // reconnection), and would then reconnect forever. It does so before this callback, which disconnects again.
        let events = tx.downgrade();
        builder = builder.on(Event::Connect, move |_, client: SocketIoClient| {
            let unsubscribed = events.upgrade().is_none_or(|tx| tx.is_closed());
            async move {
                if unsubscribed {
                    let _ = client.disconnect().await;
                }
            }
            .boxed()
        });

        // `Close` is only reported when the server disconnects us, after the events sent before it. A network drop
        // does not report it: rust_socketio reconnects. This callback owns the only sender, so it ends the stream.
        let mut tx = Some(tx);
        builder = builder.on(Event::Close, move |_, _| {
            drop(tx.take());
            std::future::ready(()).boxed()
        });

        let client = builder
            .connect()
            .await
            .map_err(|e| Error::SocketIo(format!("failed to connect to Socket.IO: {}", with_causes(&e))))?;

        Ok(EventSubscription {
            client: Some(client),
            runtime: Handle::current(),
            receiver: rx,
        })
    }
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
