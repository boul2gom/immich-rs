#![cfg(not(target_arch = "wasm32"))]

mod common;

use anyhow::Result;
use immich_models::admin::notifications::{EmailTemplate, TemplateDTO};
use immich_rs::UploadId;
use pretty_assertions::assert_eq;
use wiremock::matchers::{body_bytes, header, method, path};
use wiremock::{Mock, ResponseTemplate};

const UPLOAD: &str = "a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6";
/// Not valid UTF-8, so a body that goes through a `String` would be altered.
const CHUNK: &[u8] = &[0xFF, 0x00, 0xD8, b'x'];

fn upload_id() -> UploadId {
    UPLOAD.parse().expect("valid UUID")
}

#[tokio::test]
async fn upload_options_are_requested_with_the_options_method() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("OPTIONS"))
        .and(path("/uploads"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client.assets().uploads().get_upload_options().await?;
    Ok(())
}

#[tokio::test]
async fn binary_bodies_are_sent_untouched_with_their_content_type() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    let asset = serde_json::json!({ "id": UPLOAD, "status": "created" });
    for (verb, route, content_type, status) in [
        ("POST", "/uploads".to_string(), "application/octet-stream", 200),
        ("PATCH", format!("/uploads/{UPLOAD}"), "application/partial-upload", 200),
        ("PUT", format!("/uploads/{UPLOAD}/sidecar"), "application/xml", 204),
    ] {
        let response = match status {
            204 => ResponseTemplate::new(204),
            _ => ResponseTemplate::new(status).set_body_json(&asset),
        };
        Mock::given(method(verb))
            .and(path(route))
            .and(header("content-type", content_type))
            .and(body_bytes(CHUNK))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
    }

    let uploads = client.assets().uploads();
    uploads
        .start_upload("sha=:AAAA:", "original-file-name=\"a.jpg\"", CHUNK)
        .await?;
    uploads.resume_upload(upload_id(), "?1", 0, CHUNK).await?;
    uploads.upload_sidecar(upload_id(), CHUNK).await?;
    Ok(())
}

#[tokio::test]
async fn debug_of_a_binary_body_prints_its_length_only() {
    let (client, _server) = common::mock_client(0).await;
    let uploads = client.assets().uploads();

    for printed in [
        format!(
            "{:?}",
            uploads
                .upload_sidecar(upload_id(), "<xmp>private</xmp>")
                .key("share-key")
        ),
        format!(
            "{:?}",
            uploads.resume_upload(upload_id(), "?1", 0, "<xmp>private</xmp>")
        ),
    ] {
        assert!(printed.contains("body: 18 bytes"), "{printed}");
        assert!(
            !printed.contains("private") && !printed.contains("share-key"),
            "{printed}"
        );
    }
}

#[tokio::test]
async fn html_preview_is_returned_as_a_byte_stream() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(method("POST"))
        .and(path("/admin/notifications/templates/album-invite/preview"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("<h1>Hello</h1>", "text/html; charset=utf-8"))
        .mount(&server)
        .await;

    let preview = client
        .admin()
        .notifications()
        .preview_notification_template_admin(EmailTemplate::AlbumInvite, TemplateDTO::new("Hello"))
        .await?;

    assert_eq!(preview.content_type(), Some("text/html; charset=utf-8"));
    assert_eq!(&preview.bytes().await?[..], b"<h1>Hello</h1>");
    Ok(())
}
