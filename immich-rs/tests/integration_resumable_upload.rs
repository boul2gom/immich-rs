#![cfg(not(target_arch = "wasm32"))]

mod common;

use std::io::{Read, Write};

use anyhow::Result;
use immich_models::assets::{AssetMediaResponseDTO, AssetMediaStatus};
use immich_rs::{AssetId, Error, ImmichClient, ImmichErrorCode, UploadId};
use pretty_assertions::assert_eq;
use wiremock::matchers::{body_bytes, header, headers, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const UPLOAD: &str = "a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6";
const DIGEST: &str = "sha=:qZk+NkcGgWq6PiVxeFDCbJzQ2J0=:";
const ASSET_DATA: &str = "original-file-name=%\"%c3%a9t%c3%a9.jpg\", file-created-at=\"2024-07-14T09:30:00Z\", \
                          file-modified-at=\"2024-07-14T09:30:00Z\"";
const LIMIT: &str = "min-size=0, max-age=604800";
/// Not valid UTF-8, so a body that goes through a `String` would be altered.
const CHUNK: &[u8] = &[0xFF, 0x00, 0xD8];

fn upload_id() -> UploadId {
    UPLOAD.parse().expect("valid UUID")
}

fn created_asset() -> AssetMediaResponseDTO {
    AssetMediaResponseDTO::new(
        UPLOAD.parse::<AssetId>().expect("valid UUID"),
        AssetMediaStatus::Created,
    )
}

/// A client whose server gives `response` to a status request.
async fn client_with_status(response: ResponseTemplate) -> (ImmichClient, MockServer) {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("GET"))
        .and(path(format!("/uploads/{UPLOAD}")))
        .respond_with(response)
        .mount(&server)
        .await;
    (client, server)
}

#[tokio::test]
async fn first_part_answered_201_gives_the_upload_id_and_no_asset() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("POST"))
        .and(path("/uploads"))
        .and(header("content-type", "application/octet-stream"))
        .and(header("repr-digest", DIGEST))
        .and(headers("x-immich-asset-data", ASSET_DATA.split(", ").collect()))
        .and(header("upload-complete", "?0"))
        .and(header("upload-length", "6"))
        .and(body_bytes(CHUNK))
        .respond_with(
            ResponseTemplate::new(201)
                .insert_header("location", format!("/api/uploads/{UPLOAD}"))
                .insert_header("upload-complete", "?0")
                .insert_header("upload-limit", LIMIT),
        )
        .expect(1)
        .mount(&server)
        .await;

    let response = client
        .assets()
        .uploads()
        .start_upload(DIGEST, ASSET_DATA, CHUNK)
        .upload_complete("?0")
        .upload_length(6)
        .await?;

    assert_eq!(response.asset, None);
    assert_eq!(response.upload_id, Some(upload_id()));
    assert_eq!(response.complete, Some(false));
    assert_eq!((response.offset, response.length), (None, None));
    assert_eq!(response.limit.as_deref(), Some(LIMIT));
    Ok(())
}

#[tokio::test]
async fn part_answered_204_gives_the_new_offset() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("PATCH"))
        .and(path(format!("/uploads/{UPLOAD}")))
        .and(header("content-type", "application/partial-upload"))
        .and(header("upload-complete", "?0"))
        .and(header("upload-offset", "3"))
        .and(body_bytes(CHUNK))
        .respond_with(
            ResponseTemplate::new(204)
                .insert_header("upload-offset", "6")
                .insert_header("upload-complete", "?0"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let response = client
        .assets()
        .uploads()
        .resume_upload(upload_id(), "?0", 3, CHUNK)
        .await?;

    assert_eq!(response.asset, None);
    assert_eq!((response.offset, response.complete), (Some(6), Some(false)));
    Ok(())
}

#[tokio::test]
async fn last_part_answered_200_gives_the_asset() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("PATCH"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(created_asset())
                .insert_header("upload-complete", "?1"),
        )
        .mount(&server)
        .await;

    let response = client
        .assets()
        .uploads()
        .resume_upload(upload_id(), "?1", 6, CHUNK)
        .await?;

    assert_eq!(response.asset, Some(created_asset()));
    assert_eq!((response.complete, response.upload_id), (Some(true), None));
    Ok(())
}

#[tokio::test]
async fn unreadable_asset_is_a_parsing_error() {
    let (client, _server) = client_with_status(ResponseTemplate::new(200).set_body_string("<html>")).await;
    let result = client.assets().uploads().get_upload_status(upload_id()).await;
    assert!(matches!(result, Err(Error::Serialization(_))), "{result:?}");
}

#[tokio::test]
async fn status_gives_every_header() -> Result<()> {
    let status = ResponseTemplate::new(204)
        .insert_header("upload-offset", "3")
        .insert_header("upload-length", "5000000000")
        .insert_header("upload-complete", "?0")
        .insert_header("upload-limit", LIMIT);
    let (client, _server) = client_with_status(status).await;

    let response = client.assets().uploads().get_upload_status(upload_id()).await?;

    assert_eq!((response.offset, response.length), (Some(3), Some(5_000_000_000)));
    assert_eq!(response.complete, Some(false));
    assert_eq!(response.limit.as_deref(), Some(LIMIT));
    Ok(())
}

#[tokio::test]
async fn options_are_requested_with_the_options_method_and_give_the_limits() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("OPTIONS"))
        .and(path("/uploads"))
        .respond_with(ResponseTemplate::new(200).insert_header("upload-limit", LIMIT))
        .expect(1)
        .mount(&server)
        .await;

    let response = client.assets().uploads().get_upload_options().await?;

    assert_eq!(response.limit.as_deref(), Some(LIMIT));
    assert_eq!(response.asset, None);
    Ok(())
}

#[tokio::test]
async fn cancel_and_sidecar_accept_an_empty_204() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    for (verb, route) in [
        ("DELETE", format!("/uploads/{UPLOAD}")),
        ("PUT", format!("/uploads/{UPLOAD}/sidecar")),
    ] {
        Mock::given(method(verb))
            .and(path(route))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
    }

    let uploads = client.assets().uploads();
    let () = uploads.cancel_upload(upload_id()).await?;
    let () = uploads.upload_sidecar(upload_id(), "<x/>").await?;
    Ok(())
}

#[tokio::test]
async fn upload_id_is_the_last_segment_of_any_location() -> Result<()> {
    for location in [
        format!("https://photos.example.com/api/uploads/{UPLOAD}"),
        format!("/api/uploads/{UPLOAD}"),
        format!("/photos/immich/api/uploads/{UPLOAD}"),
        format!("uploads/{UPLOAD}"),
        UPLOAD.to_string(),
        format!("/api/uploads/{UPLOAD}/?key=a/b"),
    ] {
        let (client, _server) =
            client_with_status(ResponseTemplate::new(204).insert_header("location", location.as_str())).await;
        let response = client.assets().uploads().get_upload_status(upload_id()).await?;
        assert_eq!(response.upload_id, Some(upload_id()), "{location}");
    }
    Ok(())
}

#[tokio::test]
async fn unreadable_header_is_an_error_naming_it() {
    for (name, value) in [
        ("location", b"/api/uploads/not-an-id".as_slice()),
        ("location", b"/"),
        ("upload-complete", b"true"),
        ("upload-offset", b"-1"),
        ("upload-length", b"-1"),
        ("upload-length", b"many"),
        ("upload-limit", b"max-size=\xFF"),
    ] {
        let (client, _server) = client_with_status(ResponseTemplate::new(204).insert_header(name, value)).await;
        let error = client
            .assets()
            .uploads()
            .get_upload_status(upload_id())
            .await
            .expect_err("an unreadable header must be an error");
        assert!(matches!(error, Error::Serialization(_)), "{error:?}");
        assert!(error.to_string().contains(name), "{name}: {error}");
    }
}

#[tokio::test]
async fn wrong_offset_is_the_usual_conflict_error() {
    let (client, server) = common::mock_client(0).await;
    let problem = serde_json::json!({
        "type": "https://iana.org/assignments/http-problem-types#mismatching-upload-offset",
        "title": "offset from request does not match offset of resource",
        "expected-offset": 3,
        "provided-offset": 6
    });
    Mock::given(method("PATCH"))
        .respond_with(
            ResponseTemplate::new(409)
                .insert_header("upload-offset", "3")
                .set_body_raw(problem.to_string(), "application/problem+json"),
        )
        .expect(1)
        .mount(&server)
        .await;

    let error = client
        .assets()
        .uploads()
        .resume_upload(upload_id(), "?1", 6, CHUNK)
        .await
        .expect_err("409 must be an error");

    assert!(error.is_conflict() && !error.is_duplicate(), "{error:?}");
    assert_eq!(error.error_code(), Some(ImmichErrorCode::Conflict));
}

/// The part was stored but its answer was lost: the automatic retry then sends an offset the server has passed.
#[tokio::test]
async fn retried_part_is_sent_again_unchanged_and_can_end_in_a_conflict() {
    let (client, server) = common::mock_client(1).await;
    let part = || Mock::given(method("PATCH")).and(path(format!("/uploads/{UPLOAD}")));
    part()
        .respond_with(ResponseTemplate::new(502))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    part().respond_with(ResponseTemplate::new(409)).mount(&server).await;

    let error = client
        .assets()
        .uploads()
        .resume_upload(upload_id(), "?0", 3, CHUNK)
        .await
        .expect_err("409 must be an error");

    assert!(error.is_conflict(), "{error:?}");
    let sent: Vec<(Option<String>, Vec<u8>)> = server
        .received_requests()
        .await
        .expect("requests are recorded")
        .into_iter()
        .map(|request| {
            let offset = request
                .headers
                .get("upload-offset")
                .and_then(|value| value.to_str().ok())
                .map(String::from);
            (offset, request.body)
        })
        .collect();
    assert_eq!(sent, vec![(Some("3".to_string()), CHUNK.to_vec()); 2]);
}

#[tokio::test]
async fn shared_link_key_is_redacted_in_the_builders_debug() {
    let (client, _server) = common::mock_client(0).await;
    let uploads = client.assets().uploads();
    for printed in [
        format!("{:?}", uploads.start_upload(DIGEST, ASSET_DATA, CHUNK).key("share-key")),
        format!(
            "{:?}",
            uploads.resume_upload(upload_id(), "?1", 3, CHUNK).key("share-key")
        ),
        format!("{:?}", uploads.get_upload_status(upload_id()).key("share-key")),
    ] {
        assert!(
            printed.contains("[REDACTED]") && !printed.contains("share-key"),
            "{printed}"
        );
    }
}

/// Immich sends a `104` before the real response each time `upload-complete` is set. `WireMock` cannot, so this server
/// writes the bytes itself.
#[tokio::test]
async fn interim_104_response_is_skipped() -> Result<()> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let base_url = format!("http://{}", listener.local_addr()?);
    let server = std::thread::spawn(move || -> std::io::Result<()> {
        let (mut stream, _) = listener.accept()?;
        let mut received = Vec::new();
        let mut buffer = [0; 1024];
        while !received.ends_with(CHUNK) {
            let read = stream.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            received.extend_from_slice(&buffer[..read]);
        }
        let location = format!("Location: /api/uploads/{UPLOAD}\r\n");
        write!(
            stream,
            "HTTP/1.1 104 Upload Resumption Supported\r\n{location}Upload-Limit: {LIMIT}\r\n\r\n\
             HTTP/1.1 201 Created\r\n{location}Upload-Complete: ?0\r\nContent-Length: 0\r\n\r\n"
        )
    });
    let client = ImmichClient::builder().base_url(base_url).max_retries(0).build()?;

    let response = client
        .assets()
        .uploads()
        .start_upload(DIGEST, ASSET_DATA, CHUNK)
        .upload_complete("?0")
        .await?;

    server.join().expect("the server thread")?;
    assert_eq!(
        (response.upload_id, response.complete),
        (Some(upload_id()), Some(false))
    );
    Ok(())
}
