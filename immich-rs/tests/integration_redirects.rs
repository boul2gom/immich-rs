#![cfg(not(target_arch = "wasm32"))]

mod common;

use immich_models::albums::CreateAlbumDTO;
use immich_rs::Error;
use pretty_assertions::assert_eq;
use wiremock::matchers::{any, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn redirect(status: u16, location: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).insert_header("Location", location)
}

#[tokio::test]
async fn redirect_to_another_server_is_refused_before_it_sees_the_credentials() {
    let (client, server) = common::mock_client(3).await;
    let other = MockServer::start().await;
    Mock::given(any())
        .respond_with(redirect(302, &format!("{}/steal?token=hunter2", other.uri())))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.server().ping_server().await.unwrap_err();

    assert_eq!(other.received_requests().await.unwrap().len(), 0);
    assert!(matches!(err, Error::Redirect(_)), "{err:?}");
    assert!(err.to_string().contains(&other.uri()), "{err}");
    assert!(!err.to_string().contains("hunter2"), "{err}");
}

#[tokio::test]
async fn redirect_inside_the_same_server_is_followed() {
    let (client, server) = common::mock_client(0).await;
    Mock::given(path("/server/ping"))
        .respond_with(redirect(302, "/moved"))
        .mount(&server)
        .await;
    Mock::given(path("/moved"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "res": "pong" })))
        .mount(&server)
        .await;

    assert_eq!(client.server().ping_server().await.unwrap().res, "pong");
}

#[tokio::test]
async fn endless_redirect_is_an_error() {
    let (client, server) = common::mock_client(0).await;
    Mock::given(any())
        .respond_with(redirect(302, "/server/ping"))
        .mount(&server)
        .await;

    let err = client.server().ping_server().await.unwrap_err();
    assert!(matches!(err, Error::Redirect(_)), "{err:?}");
}

#[tokio::test]
async fn post_is_never_replayed_as_a_get() {
    for status in [301, 302] {
        let (client, server) = common::mock_client(0).await;
        Mock::given(method("POST"))
            .respond_with(redirect(status, "/albums"))
            .mount(&server)
            .await;

        let err = client
            .albums()
            .create_album(CreateAlbumDTO::new("A"))
            .await
            .unwrap_err();

        assert!(matches!(err, Error::Redirect(_)), "{status}: {err:?}");
        assert!(err.to_string().contains(&server.uri()), "{status}: {err}");
        assert_eq!(server.received_requests().await.unwrap().len(), 1, "{status}");
    }
}

#[tokio::test]
async fn post_is_replayed_with_its_body_when_the_redirect_keeps_it() {
    let (client, server) = common::mock_client(0).await;
    Mock::given(path("/albums"))
        .respond_with(redirect(308, "/moved"))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path("/moved"))
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let _ = client.albums().create_album(CreateAlbumDTO::new("A")).await;

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[1].body, requests[0].body);
}

/// A streamed body cannot be sent twice, so the HTTP client gives the redirect itself back.
#[tokio::test]
async fn redirected_upload_names_the_address_to_use() {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("POST"))
        .respond_with(redirect(308, "https://photos.example.com/assets?token=hunter2"))
        .mount(&server)
        .await;

    let err = client
        .upload_asset_bytes(b"x".to_vec(), immich_rs::UploadBytesOptions::new("a.jpg"))
        .await
        .unwrap_err();

    assert!(matches!(err, Error::Redirect(_)), "{err:?}");
    assert!(err.to_string().contains("https://photos.example.com"), "{err}");
    assert!(!err.to_string().contains("hunter2"), "{err}");
}
