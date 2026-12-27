#![cfg(not(target_arch = "wasm32"))]

mod common;

use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use anyhow::Result;
use immich_rs::{AssetId, Error, ImmichClient, RequestConfig};
use pretty_assertions::assert_eq;
use reqwest::header::{HeaderMap, HeaderValue};
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, ResponseTemplate};

/// A successful ping verifies the server can be reached without any credentials.
#[tokio::test]
async fn ping_server_without_credentials_sends_no_auth_headers() -> Result<()> {
    let (client, server) = common::mock_unauthenticated_client(0).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .mount(&server)
        .await;

    let ping = client.server().ping_server().await?;
    assert_eq!(ping.res, "pong");

    let requests = server.received_requests().await.expect("recording enabled");
    assert_eq!(requests.len(), 1);
    assert!(requests[0].headers.get("x-api-key").is_none());
    assert!(requests[0].headers.get("authorization").is_none());
    Ok(())
}

/// Credentials must never leak through `Debug` of the client or its builder.
#[test]
fn debug_output_redacts_credentials() -> Result<()> {
    let builder = immich_rs::ImmichClient::builder()
        .base_url("http://localhost:2283/api/")
        .api_key("super-secret-api-key");
    let builder_debug = format!("{builder:?}");
    assert!(!builder_debug.contains("super-secret-api-key"));
    assert!(builder_debug.contains("[REDACTED]"));

    let client = builder.build()?;
    let client_debug = format!("{client:?}");
    assert!(!client_debug.contains("super-secret-api-key"));

    let bearer = immich_rs::ImmichClient::builder()
        .base_url("http://localhost:2283/api/")
        .bearer_token("super-secret-jwt")
        .build()?;
    assert!(!format!("{bearer:?}").contains("super-secret-jwt"));
    Ok(())
}

/// Empty credentials are rejected at build time instead of sending blank headers.
#[test]
fn empty_credentials_are_rejected() {
    let empty_key = immich_rs::ImmichClient::builder()
        .base_url("http://localhost:2283/api/")
        .api_key("  ")
        .build();
    assert!(matches!(empty_key, Err(immich_rs::Error::Validation(_))));

    let empty_token = immich_rs::ImmichClient::builder()
        .base_url("http://localhost:2283/api/")
        .bearer_token("")
        .build();
    assert!(matches!(empty_token, Err(immich_rs::Error::Validation(_))));
}

/// The default `User-Agent` identifies the SDK and the API key header is sent.
#[tokio::test]
async fn requests_carry_default_user_agent_and_api_key() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .and(header("x-api-key", "test-api-key-00000000-0000-0000-0000-000000000000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .expect(1)
        .mount(&server)
        .await;

    client.server().ping_server().await?;

    let requests = server.received_requests().await.expect("recording enabled");
    let user_agent = requests[0]
        .headers
        .get("user-agent")
        .expect("user-agent header")
        .to_str()?
        .to_owned();
    assert!(user_agent.starts_with("immich-rs/"), "got {user_agent}");
    Ok(())
}

/// Verifies that bearer token authentication sends the `Authorization: Bearer <token>` header.
#[tokio::test]
async fn bearer_token_auth_sends_authorization_header() -> Result<()> {
    let server = wiremock::MockServer::start().await;
    let client = immich_rs::ImmichClient::builder()
        .base_url(server.uri())
        .bearer_token("secret-jwt-token")
        .max_retries(0)
        .build()?;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .and(header("Authorization", "Bearer secret-jwt-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .mount(&server)
        .await;

    let ping = client.server().ping_server().await?;
    assert_eq!(ping.res, "pong");
    Ok(())
}

/// A 401 from the users endpoint maps to `Error::User` (module-tagged errors).
#[tokio::test]
async fn unauthorized_response_maps_to_user_error() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    Mock::given(method("GET"))
        .and(path("/users/me"))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "message": "Unauthorized",
            "error": "Unauthorized",
            "statusCode": 401
        })))
        .mount(&server)
        .await;

    let result = client.users().get_my_user().await;
    match result {
        Err(ref err @ immich_rs::Error::User(ref details)) => {
            assert_eq!(details.status, reqwest::StatusCode::UNAUTHORIZED);
            assert_eq!(details.kind, immich_rs::ErrorKind::Unauthorized);
            assert_eq!(details.message, "Unauthorized");
            assert!(err.is_unauthorized());
        }
        other => panic!("expected User error on 401 from users endpoint, got: {other:?}"),
    }
    Ok(())
}

/// A 403 Forbidden from the authentication endpoint maps to `Error::Auth` with `ErrorKind::Forbidden`.
#[tokio::test]
async fn forbidden_response_maps_to_auth_error() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    Mock::given(method("POST"))
        .and(path("/auth/validateToken"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("X-Correlation-ID", "req-123")
                .set_body_json(serde_json::json!({"message": ["Forbidden", "Token expired"]})),
        )
        .mount(&server)
        .await;

    let result = client.authentication().validate_access_token().await;
    match result {
        Err(immich_rs::Error::Auth(details)) => {
            assert_eq!(details.kind, immich_rs::error::ErrorKind::Forbidden);
            assert_eq!(details.message, "Forbidden, Token expired");
            assert_eq!(details.correlation_id.as_deref(), Some("req-123"));
        }
        other => panic!("expected Error::Auth(Forbidden), got: {other:?}"),
    }
    Ok(())
}

/// `ImmichClient::new` sets base URL and API key directly.
#[test]
fn immich_client_new_constructor_builds_client_properly() -> Result<()> {
    let client = immich_rs::ImmichClient::new("http://localhost:2283/api", "my-key")?;
    assert_eq!(client.base_url().as_str(), "http://localhost:2283/api/");
    Ok(())
}

/// `ImmichClientBuilder::from_env_map` populates client from key-value lookup without mutating process environment.
#[test]
fn immich_client_from_env_map_reads_variables_and_builds() -> Result<()> {
    let mut vars = std::collections::HashMap::new();
    vars.insert("IMMICH_INSTANCE_URL", "http://env-host:2283/api".to_string());
    vars.insert("IMMICH_API_KEY", "env-key".to_string());

    let client = immich_rs::ImmichClient::builder()
        .from_env_map(|key| vars.get(key).cloned())?
        .build()?;
    assert_eq!(client.base_url().as_str(), "http://env-host:2283/api/");
    Ok(())
}

/// `ImmichClientBuilder::from_env_map` fails when required URL variable is missing.
#[test]
fn immich_client_from_env_map_fails_when_url_missing() {
    let vars = std::collections::HashMap::<String, String>::new();
    let res = immich_rs::ImmichClient::builder().from_env_map(|key| vars.get(key).cloned());
    assert!(res.is_err());
}

#[test]
fn debug_hides_header_values_and_url_credentials() {
    let mut headers = HeaderMap::new();
    headers.insert("cf-access-client-secret", HeaderValue::from_static("hunter2"));
    headers.append("cf-access-client-secret", HeaderValue::from_static("hunter2-bis"));
    let builder = ImmichClient::builder()
        .base_url("https://me:hunter2@example.com/api")
        .api_key("k")
        .default_headers(headers);
    let shown = format!("{builder:?}");
    assert!(
        shown.contains("cf-access-client-secret") && shown.contains("example.com") && !shown.contains("hunter2"),
        "{shown}"
    );

    let client = builder.build().unwrap();
    let shown = format!("{client:?}");
    assert!(
        shown.contains("cf-access-client-secret") && shown.contains("example.com") && !shown.contains("hunter2"),
        "{shown}"
    );
    assert_eq!(client.base_url().password(), Some("hunter2"));

    let request = format!("{:?}", client.server().ping_server().header("x-proxy", "hunter2"));
    assert!(request.contains("x-proxy") && !request.contains("hunter2"), "{request}");
}

#[test]
fn request_config_debug_hides_headers_inserted_through_the_public_field() {
    let mut config = RequestConfig::new();
    config.headers.append("x-proxy", HeaderValue::from_static("hunter2"));
    config
        .headers
        .append("x-proxy", HeaderValue::from_static("hunter2-bis"));

    let shown = format!("{config:?}");
    assert!(shown.contains("x-proxy") && !shown.contains("hunter2"), "{shown}");
}

/// Without a scheme, `me:hunter2@host` parses as the scheme `me` followed by an opaque path holding the password.
#[test]
fn unusable_base_url_is_never_printed() {
    for base_url in ["me:hunter2@example.com/api", "https://me:hunter2@exa mple.com/api"] {
        let builder = ImmichClient::builder().base_url(base_url).api_key("k");
        let shown = format!("{builder:?}");
        assert!(shown.contains("<invalid URL>") && !shown.contains("hunter2"), "{shown}");

        let err = builder.build().unwrap_err();
        assert!(!format!("{err} {err:?}").contains("hunter2"), "{err:?}");
    }
}

#[tokio::test]
async fn transport_errors_do_not_leak_the_share_key() {
    let client = ImmichClient::builder()
        .base_url("http://127.0.0.1:1/api")
        .api_key("k")
        .max_retries(0)
        .build()
        .unwrap();
    let id = uuid::Uuid::new_v4();
    let err = client
        .assets()
        .get_asset_info(AssetId::from(id))
        .key("hunter2")
        .await
        .unwrap_err();

    let Error::Transport(transport) = &err else {
        panic!("expected a transport error, got {err:?}");
    };
    assert!(transport.is_connect());
    assert!(std::error::Error::source(transport).is_some());
    assert!(
        format!("{err}").contains(&format!("127.0.0.1:1/api/assets/{id}")),
        "{err}"
    );
    assert!(!format!("{err} {err:?}").contains("hunter2"), "{err:?}");
}

#[tokio::test]
async fn timeout_errors_stay_recognizable_without_the_share_key() {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_delay(Duration::from_secs(30)))
        .mount(&server)
        .await;

    let err = client
        .get("/slow")
        .query_param("key", "hunter2")
        .timeout(Duration::from_millis(50))
        .await
        .unwrap_err();

    assert!(err.is_timeout(), "{err:?}");
    assert!(!format!("{err} {err:?}").contains("hunter2"), "{err:?}");
}

/// Forwards to `reqwest` and wraps its errors directly, as a caller's own connector may do.
#[derive(Clone)]
struct RawConnector(reqwest::Client);

impl tower_service::Service<reqwest::Request> for RawConnector {
    type Response = reqwest::Response;
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = std::result::Result<reqwest::Response, Error>> + Send>>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<std::result::Result<(), Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: reqwest::Request) -> Self::Future {
        let response = self.0.execute(request);
        Box::pin(async move { response.await.map_err(Error::Transport) })
    }
}

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl std::io::Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn custom_connector_errors_and_retry_logs_do_not_leak_the_share_key() {
    let logs = LogBuffer::default();
    let writer = logs.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let client = ImmichClient::builder()
        .base_url("http://me:hunter2@127.0.0.1:1/api")
        .api_key("k")
        .max_retries(1)
        .connector(RawConnector(reqwest::Client::new()))
        .build()
        .unwrap();
    let err = client
        .assets()
        .get_asset_info(AssetId::from(uuid::Uuid::new_v4()))
        .key("hunter2")
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Transport(_)), "{err:?}");
    assert!(!format!("{err} {err:?}").contains("hunter2"), "{err:?}");

    let logged = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(
        logged.contains("retrying HTTP request") && logged.contains("127.0.0.1:1/api/assets/"),
        "{logged}"
    );
    assert!(!logged.contains("hunter2"), "{logged}");
}

#[test]
fn raw_request_debug_hides_shared_link_credentials_only() {
    let client = ImmichClient::new("http://localhost:2283/api", "k").unwrap();

    let shown = format!(
        "{:?}",
        client
            .get("/assets/x")
            .query_param("key", "hunter2")
            .query_param("slug", "hunter2-slug")
            .query_param("size", "preview")
    );
    assert!(shown.contains("preview") && shown.contains("[REDACTED]"), "{shown}");
    assert!(!shown.contains("hunter2"), "{shown}");

    let in_path = format!("{:?}", client.get("/assets/x?key=hunter2"));
    assert!(
        in_path.contains("/assets/x") && !in_path.contains("hunter2"),
        "{in_path}"
    );
}
