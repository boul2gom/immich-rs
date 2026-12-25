use futures_util::StreamExt;
use pretty_assertions::assert_eq;
use reqwest::header::HeaderMap;
use serde_json::json;

use super::*;
use crate::client::ImmichClientBuilder;

const TEST_CA_PEM: &[u8] = include_bytes!("../tests/fixtures/tls/ca.pem");
const TEST_CLIENT_CERT_PEM: &[u8] = include_bytes!("../tests/fixtures/tls/client.pem");
const TEST_CLIENT_KEY_PEM: &[u8] = include_bytes!("../tests/fixtures/tls/client.key");

fn builder() -> ImmichClientBuilder {
    ImmichClient::builder().base_url("https://photos.example.com/api")
}

fn header_map<const N: usize>(headers: [(&'static str, &[u8]); N]) -> HeaderMap {
    headers
        .into_iter()
        .map(|(name, value)| (name.parse().unwrap(), HeaderValue::from_bytes(value).unwrap()))
        .collect()
}

fn opening_headers(builder: ImmichClientBuilder) -> Vec<(String, HeaderValue)> {
    build_opening_headers(&builder.build().unwrap())
}

fn header(name: &str, value: &'static str) -> (String, HeaderValue) {
    (name.to_string(), HeaderValue::from_static(value))
}

/// Builds the client, which must succeed, and returns the validation message of `subscribe_events`.
async fn subscribe_validation_error(builder: ImmichClientBuilder) -> String {
    let client = builder.build().expect("build() must not fail because of live events");
    match client.subscribe_events().await {
        Err(Error::Validation(message)) => message,
        other => panic!("expected Error::Validation, got {other:?}"),
    }
}

#[test]
fn map_socket_event_routes_all_known_events_and_custom_other_events() {
    let cases = [
        (
            Event::Custom("on_upload_success".into()),
            Payload::Text(vec![json!({"id": "asset-1"})]),
            Some(ServerEvent::UploadSuccess(json!({"id": "asset-1"}))),
        ),
        (
            Event::Custom("on_asset_delete".into()),
            Payload::Text(vec![json!("asset-2")]),
            Some(ServerEvent::AssetDelete(json!("asset-2"))),
        ),
        (
            Event::Custom("on_asset_trash".into()),
            Payload::Text(vec![json!(["a", "b"])]),
            Some(ServerEvent::AssetTrash(json!(["a", "b"]))),
        ),
        (
            Event::Custom("on_person_thumbnail".into()),
            Payload::Text(vec![json!("person-1")]),
            Some(ServerEvent::PersonThumbnail(json!("person-1"))),
        ),
        (
            Event::Custom("on_server_version".into()),
            Payload::Text(vec![json!({"major": 3, "minor": 3, "patch": 5})]),
            Some(ServerEvent::ServerVersion(json!({"major": 3, "minor": 3, "patch": 5}))),
        ),
        (
            Event::Custom("on_config_update".into()),
            Payload::Text(vec![json!({"oauth": true})]),
            Some(ServerEvent::ConfigUpdate(json!({"oauth": true}))),
        ),
        (
            // What rust_socketio makes of an event sent without data.
            Event::Message,
            Payload::Text(vec![json!("on_config_update")]),
            Some(ServerEvent::ConfigUpdate(json!(null))),
        ),
        (
            Event::Custom("on_new_future_event".into()),
            Payload::Text(vec![json!(1), json!(2)]),
            Some(ServerEvent::Other {
                event: "on_new_future_event".into(),
                payload: json!([1, 2]),
            }),
        ),
        (
            Event::Message,
            Payload::Binary(b"hello".as_slice().into()),
            Some(ServerEvent::Other {
                event: "message".into(),
                payload: json!({"binary_len": 5}),
            }),
        ),
    ];

    for (ev, payload, expected) in cases {
        assert_eq!(map_socket_event(ev, payload), expected);
    }
}

#[test]
fn map_socket_event_ignores_internal_lifecycle_events() {
    for lifecycle in [Event::Connect, Event::Close, Event::Error] {
        assert_eq!(map_socket_event(lifecycle, Payload::Text(vec![json!("ignored")])), None);
    }
}

#[test]
fn socket_url_appends_the_endpoint_to_the_base_path_without_credentials() {
    for (base_url, expected) in [
        ("https://h/api/", "https://h/api/socket.io/"),
        ("https://h/photos/api/", "https://h/photos/api/socket.io/"),
        ("https://me:pw@h/api/", "https://h/api/socket.io/"),
        ("http://h:2283/", "http://h:2283/socket.io/"),
    ] {
        assert_eq!(socket_url(&Url::parse(base_url).unwrap()).unwrap().as_str(), expected);
    }
}

#[test]
fn build_opening_headers_supports_both_api_key_and_bearer_auth() {
    assert_eq!(
        opening_headers(builder().api_key("secret-key")),
        vec![header("x-api-key", "secret-key")]
    );
    assert_eq!(
        opening_headers(builder().bearer_token("jwt-token-xyz")),
        vec![header("authorization", "Bearer jwt-token-xyz")]
    );
    assert_eq!(opening_headers(builder()), Vec::new());
}

#[test]
fn build_opening_headers_forwards_default_headers_and_lets_client_credentials_win() {
    let headers = opening_headers(
        builder()
            .default_headers(header_map([("cf-access-client-id", b"proxy"), ("x-api-key", b"old")]))
            .api_key("new"),
    );

    assert_eq!(
        headers,
        vec![header("cf-access-client-id", "proxy"), header("x-api-key", "new")]
    );
    assert!(headers.iter().all(|(_, value)| value.is_sensitive()));
}

#[test]
fn build_opening_headers_sends_base_url_credentials_unless_a_bearer_token_is_set() {
    let with_credentials = || builder().base_url("https://me:pw@photos.example.com/api");

    assert_eq!(
        opening_headers(with_credentials()),
        vec![header("authorization", "Basic bWU6cHc=")]
    );
    assert_eq!(
        opening_headers(with_credentials().api_key("key")),
        vec![header("authorization", "Basic bWU6cHc="), header("x-api-key", "key")]
    );
    assert_eq!(
        opening_headers(with_credentials().bearer_token("token")),
        vec![header("authorization", "Bearer token")]
    );
}

#[tokio::test]
async fn subscribe_events_names_the_default_header_it_cannot_send_without_its_value() {
    let message =
        subscribe_validation_error(builder().default_headers(header_map([("x-proxy", b"hunter2\xff")]))).await;

    assert!(message.contains("x-proxy"), "unexpected message: {message}");
    assert!(!message.contains("hunter2"), "leaked value: {message}");
}

#[tokio::test]
async fn subscribe_events_rejects_a_ready_made_reqwest_identity() {
    #[cfg(feature = "rustls")]
    let identity = reqwest::Identity::from_pem(&[TEST_CLIENT_CERT_PEM, TEST_CLIENT_KEY_PEM].concat()).unwrap();
    #[cfg(not(feature = "rustls"))]
    let identity = reqwest::Identity::from_pkcs8_pem(TEST_CLIENT_CERT_PEM, TEST_CLIENT_KEY_PEM).unwrap();

    let message = subscribe_validation_error(builder().client_identity(identity)).await;

    assert!(message.contains("`client_identity`"), "unexpected message: {message}");
    assert!(
        message.contains("`client_identity_pem`"),
        "unexpected message: {message}"
    );
    assert!(message.contains("PKCS#8"), "unexpected message: {message}");
}

#[tokio::test]
async fn subscribe_events_rejects_a_ready_made_reqwest_certificate() {
    let certificate = reqwest::Certificate::from_pem(TEST_CA_PEM).unwrap();

    let message = subscribe_validation_error(builder().add_root_certificate(certificate)).await;

    assert!(
        message.contains("`add_root_certificate`"),
        "unexpected message: {message}"
    );
    assert!(
        message.contains("`add_root_certificate_pem`"),
        "unexpected message: {message}"
    );
}

// Without `rustls`, `build()` itself refuses this key.
#[cfg(feature = "rustls")]
#[tokio::test]
async fn subscribe_events_rejects_a_pkcs1_client_key_that_https_requests_accept() {
    const PKCS1_KEY_PEM: &[u8] = include_bytes!("../tests/fixtures/tls/client_pkcs1.key");

    for builder in [
        builder().client_identity_pem(TEST_CLIENT_CERT_PEM, PKCS1_KEY_PEM),
        builder().client_identity_pem_bundle([TEST_CLIENT_CERT_PEM, PKCS1_KEY_PEM].concat()),
    ] {
        let message = subscribe_validation_error(builder).await;
        assert!(
            message.contains("`client_identity_pem`"),
            "unexpected message: {message}"
        );
        assert!(message.contains("PKCS#8"), "unexpected message: {message}");
    }
}

#[tokio::test]
async fn event_subscription_implements_futures_stream() {
    let (tx, rx) = mpsc::unbounded_channel();
    tx.send(ServerEvent::AssetDelete(json!("id-1"))).unwrap();
    tx.send(ServerEvent::Other {
        event: "on_job".into(),
        payload: json!({"active": 2}),
    })
    .unwrap();
    drop(tx);

    let sub = EventSubscription::from_receiver(rx);
    let collected: Vec<ServerEvent> = sub.collect().await;
    assert_eq!(
        collected,
        vec![
            ServerEvent::AssetDelete(json!("id-1")),
            ServerEvent::Other {
                event: "on_job".into(),
                payload: json!({"active": 2}),
            },
        ]
    );
}
