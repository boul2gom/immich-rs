#![cfg(not(target_arch = "wasm32"))]

mod common;

use std::time::Duration;

use anyhow::Result;
use immich_models::albums::CreateAlbumDTO;
use pretty_assertions::assert_eq;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn retries_on_429_with_retry_after_and_then_succeeds() -> Result<()> {
    let (client, server) = common::mock_client(3).await;

    // Fail twice with 429 + Retry-After: 0, succeed on the third attempt
    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .up_to_n_times(2)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .mount(&server)
        .await;

    let result = client.server().ping_server().await?;
    assert_eq!(result.res, "pong");
    Ok(())
}

#[tokio::test]
async fn retries_on_503() -> Result<()> {
    let (client, server) = common::mock_client(2).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .mount(&server)
        .await;

    let result = client.server().ping_server().await?;
    assert_eq!(result.res, "pong");
    Ok(())
}

#[tokio::test]
async fn does_not_retry_on_404() -> Result<()> {
    let (client, server) = common::mock_client(3).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.server().ping_server().await;
    assert!(result.is_err(), "expected error on 404");
    Ok(())
}

#[tokio::test]
async fn does_not_retry_on_401() -> Result<()> {
    let (client, server) = common::mock_client(3).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(401).set_body_json(serde_json::json!({
            "message": "Unauthorized",
            "statusCode": 401
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.server().ping_server().await;
    assert!(result.is_err(), "expected error on 401, got: {result:?}");
    Ok(())
}

#[tokio::test]
async fn internal_server_error_500_retried_on_idempotent_get_but_not_post() -> Result<()> {
    let (client, server) = common::mock_client(3).await;

    // 1. GET is idempotent: retries on 500
    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(500))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"res": "pong"})))
        .mount(&server)
        .await;

    let result = client.server().ping_server().await?;
    assert_eq!(result.res, "pong");

    // 2. POST is non-idempotent: must NOT retry on 500
    Mock::given(method("POST"))
        .and(path("/albums"))
        .respond_with(ResponseTemplate::new(500).set_body_json(serde_json::json!({
            "message": "Database write failed",
            "statusCode": 500
        })))
        .expect(1)
        .mount(&server)
        .await;

    let create_payload = CreateAlbumDTO::new("Vacation");
    let post_result = client.albums().create_album(create_payload).await;
    assert!(post_result.is_err(), "POST should not be retried on 500");

    Ok(())
}

#[tokio::test]
async fn returns_error_when_all_retries_exhausted() -> Result<()> {
    let (client, server) = common::mock_client(2).await;

    Mock::given(method("GET"))
        .and(path("/server/ping"))
        .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "0"))
        .expect(3)
        .mount(&server)
        .await;

    let result = client.server().ping_server().await;
    assert!(result.is_err(), "expected error after exhausting retries");
    Ok(())
}

#[tokio::test]
async fn post_the_server_may_have_processed_is_sent_once() {
    let (client, server) = common::mock_client(3).await;
    Mock::given(method("POST"))
        .and(path("/albums"))
        .respond_with(ResponseTemplate::new(201).set_delay(Duration::from_secs(5)))
        .expect(1)
        .mount(&server)
        .await;
    let err = client
        .albums()
        .create_album(CreateAlbumDTO::new("Slow"))
        .timeout(Duration::from_millis(100))
        .await
        .unwrap_err();
    assert!(err.is_timeout() && !err.is_retryable(), "{err:?}");

    let (client, server) = common::mock_client(3).await;
    Mock::given(method("POST"))
        .and(path("/albums"))
        .respond_with(ResponseTemplate::new(504))
        .expect(1)
        .mount(&server)
        .await;
    let err = client
        .albums()
        .create_album(CreateAlbumDTO::new("Slow"))
        .await
        .unwrap_err();
    assert!(!err.is_retryable(), "{err:?}");
}

/// The server recognizes the checksum of a file it already has, so sending one again cannot duplicate it.
#[tokio::test]
async fn upload_is_sent_again_after_a_gateway_timeout() -> Result<()> {
    let (client, server) = common::mock_client(1).await;
    Mock::given(method("POST"))
        .and(path("/assets"))
        .respond_with(ResponseTemplate::new(504))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/assets"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": "00000000-0000-0000-0000-000000000001",
            "status": "created"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client
        .upload_asset_bytes(b"x".to_vec(), immich_rs::UploadBytesOptions::new("a.jpg"))
        .await?;
    Ok(())
}

/// Starts a server that cuts its first connection after reading the request, then answers `body`.
/// Returns its address and the number of connections received.
async fn server_cutting_the_first_connection(
    body: &'static str,
) -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let connections = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = std::sync::Arc::clone(&connections);
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let is_first = counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst) == 0;
            let _ = socket.read(&mut [0; 4096]).await;
            if !is_first {
                let response = format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len());
                let _ = socket.write_all(response.as_bytes()).await;
            }
        }
    });
    (address, connections)
}

#[tokio::test]
async fn cut_connection_is_retried_for_a_get_but_not_for_a_post() -> Result<()> {
    let client = |url: String| immich_rs::ImmichClient::new(url, "key");

    let (url, _) = server_cutting_the_first_connection(r#"{"res":"pong"}"#).await;
    assert_eq!(client(url)?.server().ping_server().await?.res, "pong");

    let (url, connections) = server_cutting_the_first_connection("{}").await;
    let created = client(url)?.albums().create_album(CreateAlbumDTO::new("Cut")).await;
    assert!(created.is_err());
    assert_eq!(connections.load(std::sync::atomic::Ordering::SeqCst), 1);
    Ok(())
}

#[tokio::test]
async fn upload_is_sent_again_after_a_cut_connection() -> Result<()> {
    let (url, _) =
        server_cutting_the_first_connection(r#"{"id":"00000000-0000-0000-0000-000000000001","status":"created"}"#)
            .await;

    let options = immich_rs::UploadBytesOptions::new("a.jpg");
    immich_rs::ImmichClient::new(url, "key")?
        .upload_asset_bytes(b"x".to_vec(), options)
        .await?;
    Ok(())
}
