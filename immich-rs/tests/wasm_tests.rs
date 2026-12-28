#![cfg(target_arch = "wasm32")]

use std::time::Duration;

use immich_rs::ImmichClient;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn wasm_client_builder_constructs_valid_client() {
    let client = ImmichClient::builder()
        .base_url("https://immich.example.com/api")
        .api_key("wasm-test-key")
        .max_retries(2)
        .build()
        .expect("client should build on wasm32");

    assert_eq!(client.base_url().as_str(), "https://immich.example.com/api/");
}

// Retrying waits between two attempts, which panics in a browser when a timer of the standard library is used.
#[wasm_bindgen_test]
async fn wasm_request_retries_then_reports_the_network_error() {
    let client = ImmichClient::builder()
        .base_url("http://localhost:1/api")
        .api_key("wasm-test-key")
        .max_retries(1)
        .global_timeout(Duration::from_secs(5))
        .build()
        .expect("client should build on wasm32");

    assert!(client.server().ping_server().await.is_err());
}

#[wasm_bindgen_test]
fn wasm_dto_roundtrip_serialization() {
    use immich_models::albums::CreateAlbumDTO;

    let dto = CreateAlbumDTO::new("WASM Album").description("Created in browser");
    let json = serde_json::to_string(&dto).expect("serialize DTO");
    let back: CreateAlbumDTO = serde_json::from_str(&json).expect("deserialize DTO");

    assert_eq!(back.album_name, "WASM Album");
    assert_eq!(back.description, Some(Some("Created in browser".to_string())));
}

/// Records the timeout of each request, then fails it.
#[derive(Clone, Default)]
struct TimeoutRecorder(std::sync::Arc<std::sync::Mutex<Vec<Option<Duration>>>>);

impl tower_service::Service<reqwest::Request> for TimeoutRecorder {
    type Response = reqwest::Response;
    type Error = immich_rs::Error;
    type Future = std::future::Ready<Result<Self::Response, Self::Error>>;

    fn poll_ready(&mut self, _: &mut std::task::Context<'_>) -> std::task::Poll<Result<(), Self::Error>> {
        std::task::Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: reqwest::Request) -> Self::Future {
        self.0.lock().unwrap().push(request.timeout().copied());
        std::future::ready(Err(immich_rs::Error::Validation("not sent".into())))
    }
}

#[wasm_bindgen_test]
async fn wasm_requests_carry_their_timeout() {
    let recorder = TimeoutRecorder::default();
    let client = ImmichClient::builder()
        .base_url("https://immich.example.com/api")
        .global_timeout(Duration::from_secs(5))
        .connector(recorder.clone())
        .build()
        .expect("client should build on wasm32");

    let _ = client.server().ping_server().await;
    let _ = client.server().ping_server().timeout(Duration::from_secs(1)).await;

    assert_eq!(
        *recorder.0.lock().unwrap(),
        [Some(Duration::from_secs(5)), Some(Duration::from_secs(1))]
    );
}
