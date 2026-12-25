#![cfg(all(feature = "socketio", not(target_arch = "wasm32")))]

use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use http::HeaderMap;
use immich_rs::client::ImmichClientBuilder;
use immich_rs::{Error, EventSubscription, ImmichClient, ServerEvent};
use pretty_assertions::assert_eq;
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{CertificateDer, PrivateKeyDer};
use serde_json::json;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio_rustls::TlsAcceptor;
use tokio_tungstenite::tungstenite::handshake::server::{Request, Response};
use tokio_tungstenite::tungstenite::{Error as WsError, Message};

const TEST_CA_PEM: &[u8] = include_bytes!("fixtures/tls/ca.pem");
const TEST_SERVER_CERT_PEM: &[u8] = include_bytes!("fixtures/tls/server.pem");
const TEST_SERVER_KEY_PEM: &[u8] = include_bytes!("fixtures/tls/server.key");
const TEST_CLIENT_CERT_PEM: &[u8] = include_bytes!("fixtures/tls/client.pem");
const TEST_CLIENT_KEY_PEM: &[u8] = include_bytes!("fixtures/tls/client.key");

/// Opening request of an event stream, as received by the test server.
#[derive(Debug)]
struct OpeningRequest {
    line: String,
    headers: HeaderMap,
}

/// What the test server does once a client has joined.
#[derive(Clone, Copy)]
struct Session {
    join_delay: Duration,
    packets: &'static [&'static str],
    then: Then,
}

#[derive(Clone, Copy)]
enum Then {
    KeepOpen,
    DropConnection,
}

/// `40` accepts the client and `42` carries an event.
const WELCOME: Session = Session {
    join_delay: Duration::ZERO,
    packets: &[
        r#"40{"sid":"socket"}"#,
        r#"42["on_upload_success",{"id":"asset-1"}]"#,
        r#"42["on_config_update"]"#,
    ],
    then: Then::KeepOpen,
};

/// A client that leaves at once does so before this server answers its join request.
const SLOW_WELCOME: Session = Session {
    join_delay: Duration::from_millis(50),
    ..WELCOME
};

/// Minimal Engine.IO server that accepts WebSocket only, like Immich.
struct EventServer {
    port: u16,
    requests: mpsc::UnboundedReceiver<OpeningRequest>,
    /// One message per event stream that has ended, whichever side ended it.
    closed: mpsc::UnboundedReceiver<()>,
}

impl EventServer {
    async fn connection_closed(&mut self) {
        tokio::time::timeout(Duration::from_secs(10), self.closed.recv())
            .await
            .expect("the connection closes within 10 seconds");
    }

    /// Waits for the only connection to close, then checks that the client, which reconnects at once, does not.
    async fn connection_closed_for_good(&mut self) {
        self.connection_closed().await;
        self.requests.try_recv().expect("the opening request");
        let second = tokio::time::timeout(Duration::from_millis(500), self.requests.recv()).await;
        assert!(second.is_err(), "the client reconnected: {second:?}");
    }

    async fn start(tls: Option<TlsAcceptor>) -> Self {
        Self::start_with_sessions(tls, [Some(WELCOME)]).await
    }

    /// Plays one session per connection, then [`WELCOME`] for the next ones. `None` is an outage: the server
    /// drops the connection at once.
    async fn start_with_sessions<const N: usize>(tls: Option<TlsAcceptor>, sessions: [Option<Session>; N]) -> Self {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("local addr").port();
        let (sender, requests) = mpsc::unbounded_channel();
        let (closed_sender, closed) = mpsc::unbounded_channel();

        tokio::spawn(async move {
            let mut sessions = sessions.into_iter();
            while let Ok((stream, _)) = listener.accept().await {
                let Some(session) = sessions.next().unwrap_or(Some(WELCOME)) else {
                    drop(stream);
                    let _ = closed_sender.send(());
                    continue;
                };
                let (tls, sender, closed_sender) = (tls.clone(), sender.clone(), closed_sender.clone());
                tokio::spawn(async move {
                    // A refused connection is an expected outcome, asserted on the client side.
                    match tls {
                        Some(acceptor) => {
                            if let Ok(stream) = acceptor.accept(stream).await {
                                let _ = serve_events(stream, sender, session).await;
                            }
                        }
                        None => {
                            let _ = serve_events(stream, sender, session).await;
                        }
                    }
                    let _ = closed_sender.send(());
                });
            }
        });

        Self { port, requests, closed }
    }
}

async fn serve_events<S>(
    stream: S,
    requests: mpsc::UnboundedSender<OpeningRequest>,
    session: Session,
) -> Result<(), WsError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    #[allow(clippy::result_large_err)]
    let record = |request: &Request, response: Response| {
        let _ = requests.send(OpeningRequest {
            line: format!("{} {}", request.method(), request.uri()),
            headers: request.headers().clone(),
        });
        Ok(response)
    };
    let mut socket = tokio_tungstenite::accept_hdr_async(stream, record).await?;
    socket
        .send(Message::text(
            r#"0{"sid":"engine","upgrades":[],"pingInterval":25000,"pingTimeout":20000}"#,
        ))
        .await?;

    while let Some(frame) = socket.next().await {
        let frame = frame?;
        // `1` is the Engine.IO packet that asks the server to close the connection.
        if frame.to_text()? == "1" {
            return Ok(());
        }
        // `40` is the Socket.IO packet that joins the default namespace.
        if frame.to_text()?.starts_with("40") {
            tokio::time::sleep(session.join_delay).await;
            for packet in session.packets {
                socket.send(Message::text(*packet)).await?;
            }
            if matches!(session.then, Then::DropConnection) {
                return Ok(());
            }
        }
    }
    Ok(())
}

enum ClientCertificate {
    NotRequested,
    Required,
}

fn tls_acceptor(client_certificate: &ClientCertificate) -> TlsAcceptor {
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = rustls::ServerConfig::builder_with_provider(Arc::clone(&provider))
        .with_safe_default_protocol_versions()
        .expect("protocol versions");
    let config = match client_certificate {
        ClientCertificate::NotRequested => config.with_no_client_auth(),
        ClientCertificate::Required => {
            let mut roots = rustls::RootCertStore::empty();
            roots
                .add(CertificateDer::from_pem_slice(TEST_CA_PEM).expect("CA"))
                .expect("add CA");
            let verifier = rustls::server::WebPkiClientVerifier::builder_with_provider(Arc::new(roots), provider)
                .build()
                .expect("client verifier");
            config.with_client_cert_verifier(verifier)
        }
    };
    let config = config
        .with_single_cert(
            vec![CertificateDer::from_pem_slice(TEST_SERVER_CERT_PEM).expect("server certificate")],
            PrivateKeyDer::from_pem_slice(TEST_SERVER_KEY_PEM).expect("server key"),
        )
        .expect("server config");
    TlsAcceptor::from(Arc::new(config))
}

fn tls_client(server: &EventServer) -> ImmichClientBuilder {
    ImmichClient::builder()
        .base_url(format!("https://127.0.0.1:{}/api", server.port))
        .api_key("test-api-key")
}

async fn next_event(subscription: &mut EventSubscription) -> Option<ServerEvent> {
    tokio::time::timeout(Duration::from_secs(10), subscription.next_event())
        .await
        .expect("an event within 10 seconds")
}

async fn assert_receives_upload(builder: ImmichClientBuilder) {
    let client = builder.build().expect("valid client");
    let mut subscription = client.subscribe_events().await.expect("subscribe");
    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"})))
    );
}

async fn connection_error(builder: ImmichClientBuilder) -> String {
    let client = builder.build().expect("valid client");
    match client.subscribe_events().await {
        Err(Error::SocketIo(message)) => message,
        other => panic!("expected Error::SocketIo, got {other:?}"),
    }
}

fn closed_port() -> u16 {
    // Find an unused port and immediately close the listener
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    listener.local_addr().expect("local addr").port()
}

#[test]
fn server_event_variants_format_and_contain_expected_data() {
    let upload_evt = ServerEvent::UploadSuccess(json!({ "id": "test-asset-123" }));
    let delete_evt = ServerEvent::AssetDelete(json!({ "id": "deleted-456" }));
    let trash_evt = ServerEvent::AssetTrash(json!({ "id": "trash-789" }));
    let person_evt = ServerEvent::PersonThumbnail(json!({ "id": "person-1" }));
    let version_evt = ServerEvent::ServerVersion(json!({ "version": "v1.132.0" }));
    let config_evt = ServerEvent::ConfigUpdate(json!({ "key": "ffmpeg" }));
    let other_evt = ServerEvent::Other {
        event: "on_custom_plugin_event".to_string(),
        payload: json!({ "status": "ok" }),
    };

    assert!(matches!(upload_evt, ServerEvent::UploadSuccess(_)));
    assert!(matches!(delete_evt, ServerEvent::AssetDelete(_)));
    assert!(matches!(trash_evt, ServerEvent::AssetTrash(_)));
    assert!(matches!(person_evt, ServerEvent::PersonThumbnail(_)));
    assert!(matches!(version_evt, ServerEvent::ServerVersion(_)));
    assert!(matches!(config_evt, ServerEvent::ConfigUpdate(_)));

    if let ServerEvent::Other { event, payload } = other_evt {
        assert_eq!(event, "on_custom_plugin_event");
        assert_eq!(payload["status"], "ok");
    } else {
        panic!("expected ServerEvent::Other");
    }
}

#[tokio::test]
async fn subscribe_events_fails_with_socket_io_error_on_closed_port() {
    let message = connection_error(
        ImmichClient::builder()
            .base_url(format!("http://me:hunter2@127.0.0.1:{}", closed_port()))
            .api_key("test-api-key"),
    )
    .await;

    assert!(
        message.contains("failed to connect to Socket.IO"),
        "unexpected msg: {message}"
    );
    // `bWU6` starts the Basic form of `me:hunter2`.
    for secret in ["hunter2", "bWU6", "test-api-key"] {
        assert!(!message.contains(secret), "leaked {secret}: {message}");
    }
}

#[tokio::test]
async fn subscribe_events_error_tells_an_untrusted_certificate_from_a_closed_port() {
    let server = EventServer::start(Some(tls_acceptor(&ClientCertificate::NotRequested))).await;

    let untrusted = connection_error(tls_client(&server)).await;
    let closed = connection_error(tls_client(&server).base_url(format!("https://127.0.0.1:{}", closed_port()))).await;

    assert!(untrusted.contains("TLS"), "unexpected message: {untrusted}");
    assert!(!closed.contains("TLS"), "unexpected message: {closed}");
    for message in [untrusted, closed] {
        assert!(!message.contains("test-api-key"), "leaked key: {message}");
    }
}

#[tokio::test]
async fn subscribe_events_opens_a_websocket_under_the_base_path_and_delivers_events() {
    let mut server = EventServer::start(None).await;
    let mut default_headers = reqwest::header::HeaderMap::new();
    default_headers.insert("cf-access-client-id", "proxy-id".parse().expect("header value"));
    let client = ImmichClient::builder()
        .base_url(format!("http://127.0.0.1:{}/photos/api", server.port))
        .api_key("test-api-key")
        .default_headers(default_headers)
        .build()
        .expect("valid client");

    let mut subscription = client.subscribe_events().await.expect("subscribe");

    let request = server.requests.recv().await.expect("opening request");
    assert_eq!(request.line, "GET /photos/api/socket.io/?EIO=4&transport=websocket");
    assert_eq!(request.headers["upgrade"], "websocket");
    assert_eq!(request.headers["host"], format!("127.0.0.1:{}", server.port));
    assert_eq!(request.headers["x-api-key"], "test-api-key");
    assert_eq!(request.headers["cf-access-client-id"], "proxy-id");

    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"})))
    );
    // Immich emits this one without any data.
    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::ConfigUpdate(json!(null)))
    );
}

fn plain_client(server: &EventServer) -> ImmichClient {
    ImmichClient::new(format!("http://127.0.0.1:{}/api", server.port), "test-api-key").expect("valid client")
}

/// What Immich does with a refused key: it accepts the client, then disconnects it (`41`) without closing the socket.
const REFUSED: Session = Session {
    join_delay: Duration::ZERO,
    packets: &[
        r#"40{"sid":"socket"}"#,
        r#"42["on_upload_success",{"id":"asset-1"}]"#,
        r#"42["error","unauthorized"]"#,
        "41",
    ],
    then: Then::KeepOpen,
};

#[tokio::test]
async fn next_event_returns_pending_events_then_none_once_the_server_disconnects_the_client() {
    let server = EventServer::start_with_sessions(None, [Some(REFUSED)]).await;

    let mut subscription = plain_client(&server).subscribe_events().await.expect("subscribe");

    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"})))
    );
    assert_eq!(next_event(&mut subscription).await, None);
    assert_eq!(next_event(&mut subscription).await, None);
    subscription
        .disconnect()
        .await
        .expect("nothing left to disconnect after the end");
}

#[tokio::test]
async fn event_stream_ends_once_the_server_disconnects_the_client() {
    let server = EventServer::start_with_sessions(None, [Some(REFUSED)]).await;

    let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");
    let events: Vec<ServerEvent> = tokio::time::timeout(Duration::from_secs(10), subscription.collect())
        .await
        .expect("the stream ends within 10 seconds");

    assert_eq!(events, vec![ServerEvent::UploadSuccess(json!({"id": "asset-1"}))]);
}

/// A network drop, after one event.
const DROPPED: Session = Session {
    join_delay: Duration::ZERO,
    packets: &[
        r#"40{"sid":"socket"}"#,
        r#"42["on_upload_success",{"id":"before-drop"}]"#,
    ],
    then: Then::DropConnection,
};

#[tokio::test]
async fn next_event_continues_after_a_network_drop_and_automatic_reconnection() {
    let mut server = EventServer::start_with_sessions(None, [Some(DROPPED)]).await;

    let mut subscription = plain_client(&server).subscribe_events().await.expect("subscribe");

    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "before-drop"})))
    );
    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"})))
    );
    for connection in ["first", "second"] {
        assert!(server.requests.try_recv().is_ok(), "missing {connection} connection");
    }
}

#[tokio::test]
async fn next_event_continues_after_an_outage_longer_than_a_series_of_reconnection_attempts() {
    let mut sessions = [None; 111];
    sessions[0] = Some(DROPPED);
    let mut server = EventServer::start_with_sessions(None, sessions).await;
    let mut subscription = plain_client(&server).subscribe_events().await.expect("subscribe");
    next_event(&mut subscription).await.expect("the event before the drop");
    server.requests.try_recv().expect("the first opening request");

    // The clock is paused to skip the delays between attempts, so a real one bounds the test.
    tokio::time::pause();
    let start = std::time::Instant::now();
    while server.requests.try_recv().is_err() {
        assert!(start.elapsed() < Duration::from_secs(10), "the client gave up");
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    tokio::time::resume();

    assert_eq!(server.closed.len(), 111, "the drop and 110 failed attempts");
    assert_eq!(
        next_event(&mut subscription).await,
        Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"})))
    );
}

#[tokio::test]
async fn disconnect_closes_the_connection_of_a_live_subscription() {
    let mut server = EventServer::start(None).await;
    let mut subscription = plain_client(&server).subscribe_events().await.expect("subscribe");
    assert!(next_event(&mut subscription).await.is_some());

    subscription.disconnect().await.expect("disconnect");

    server.connection_closed_for_good().await;
}

#[tokio::test]
async fn dropping_a_live_subscription_closes_its_connection() {
    let mut server = EventServer::start(None).await;
    let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");

    // Stream adapters consume the subscription, so the caller cannot call `disconnect()`.
    let events: Vec<ServerEvent> = subscription.take(1).collect().await;

    assert_eq!(events, vec![ServerEvent::UploadSuccess(json!({"id": "asset-1"}))]);
    server.connection_closed_for_good().await;
}

#[test]
fn dropping_a_live_subscription_outside_the_runtime_closes_its_connection() {
    let runtime = tokio::runtime::Runtime::new().expect("runtime");
    let (mut server, subscription) = runtime.block_on(async {
        let server = EventServer::start_with_sessions(None, [Some(SLOW_WELCOME)]).await;
        let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");
        (server, subscription)
    });

    drop(subscription);

    runtime.block_on(server.connection_closed_for_good());
}

#[tokio::test]
async fn dropping_a_subscription_before_the_server_accepts_it_does_not_reconnect() {
    let mut server = EventServer::start_with_sessions(None, [Some(SLOW_WELCOME)]).await;
    let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");

    drop(subscription);

    server.connection_closed_for_good().await;
}

#[tokio::test]
async fn disconnecting_a_subscription_before_the_server_accepts_it_does_not_reconnect() {
    let mut server = EventServer::start_with_sessions(None, [Some(SLOW_WELCOME)]).await;
    let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");

    subscription.disconnect().await.expect("disconnect");

    server.connection_closed_for_good().await;
}

#[tokio::test]
async fn dropping_a_subscription_during_an_outage_does_not_leave_it_connected() {
    let mut server = EventServer::start_with_sessions(None, [Some(DROPPED), None]).await;
    let subscription = plain_client(&server).subscribe_events().await.expect("subscribe");
    server.connection_closed().await;
    server.requests.try_recv().expect("the first opening request");
    // The outage: the client has failed to reconnect and is waiting before its next attempt.
    server.connection_closed().await;

    drop(subscription);

    // The library cannot be stopped before it reaches the server again, but it must then leave for good.
    server.connection_closed_for_good().await;
}

#[tokio::test]
async fn subscribe_events_over_tls_requires_a_trusted_server_certificate() {
    let server = EventServer::start(Some(tls_acceptor(&ClientCertificate::NotRequested))).await;

    connection_error(tls_client(&server)).await;
    assert_receives_upload(tls_client(&server).add_root_certificate_pem(TEST_CA_PEM)).await;
    // The CA comes second: every certificate of a bundle must be trusted, not only the first.
    let ca_bundle = [b"# Private CAs\n", TEST_CLIENT_CERT_PEM, TEST_CA_PEM].concat();
    assert_receives_upload(tls_client(&server).add_root_certificate_pem(ca_bundle)).await;
    let ca_der = CertificateDer::from_pem_slice(TEST_CA_PEM).expect("CA");
    assert_receives_upload(tls_client(&server).add_root_certificate_der(&ca_der)).await;
    assert_receives_upload(tls_client(&server).danger_accept_invalid_certs(true)).await;
}

#[tokio::test]
async fn subscribe_events_over_mtls_sends_the_client_certificate() {
    let server = EventServer::start(Some(tls_acceptor(&ClientCertificate::Required))).await;
    let trusting_client = || tls_client(&server).add_root_certificate_pem(TEST_CA_PEM);

    connection_error(trusting_client()).await;
    assert_receives_upload(trusting_client().client_identity_pem(TEST_CLIENT_CERT_PEM, TEST_CLIENT_KEY_PEM)).await;
    let bundle = [TEST_CLIENT_CERT_PEM, TEST_CLIENT_KEY_PEM].concat();
    assert_receives_upload(trusting_client().client_identity_pem_bundle(bundle)).await;
}
