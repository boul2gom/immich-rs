#![cfg(all(feature = "fs", not(target_arch = "wasm32")))]

mod common;

use std::pin::pin;
use std::time::Duration;

use anyhow::Result;
use futures_util::StreamExt;
use immich_rs::prelude::*;
use tempfile::tempdir;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, ResponseTemplate};

#[tokio::test]
async fn request_config_applies_custom_headers_and_custom_timeout() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    Mock::given(method("GET"))
        .and(path("/albums"))
        .and(header("x-custom-tenant", "tenant-alpha-42"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let res = client
        .albums()
        .get_all_albums()
        .header("x-custom-tenant", "tenant-alpha-42")
        .timeout(Duration::from_secs(5))
        .await?;

    assert_eq!(res.len(), 0);
    Ok(())
}

#[tokio::test]
async fn request_config_timeout_triggers_timeout_error_when_server_is_slow() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    Mock::given(method("GET"))
        .and(path("/albums"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_delay(Duration::from_millis(400))
                .set_body_json(serde_json::json!([])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .albums()
        .get_all_albums()
        .timeout(Duration::from_millis(50))
        .await
        .unwrap_err();

    assert!(
        err.is_timeout(),
        "Expected timeout error when request exceeds timeout, got: {err:?}"
    );
    Ok(())
}

#[tokio::test]
async fn upload_bulk_skips_upstream_duplicates_via_bulk_upload_check() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    let dir = tempdir()?;
    let file1 = dir.path().join("duplicate.jpg");
    let file2 = dir.path().join("fresh.jpg");
    // Much slower to read than the second file: the check must still follow the order of the list.
    tokio::fs::write(&file1, vec![1; 20_000_000]).await?;
    tokio::fs::write(&file2, b"fresh-content").await?;

    let existing_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-0000000000aa").unwrap();
    let fresh_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-0000000000bb").unwrap();

    // 1. Mock bulk-upload-check
    Mock::given(method("POST"))
        .and(path("/assets/bulk-upload-check"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "results": [
                {
                    "id": "0",
                    "action": "reject",
                    "reason": "duplicate",
                    "assetId": existing_id
                },
                {
                    "id": "1",
                    "action": "accept"
                }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    // 2. Mock upload for only fresh.jpg
    Mock::given(method("POST"))
        .and(path("/assets"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": fresh_id,
            "status": "created"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let items = vec![UploadOptions::new(&file1), UploadOptions::new(&file2)];
    let mut stream = pin!(client.upload_bulk(items).check_duplicates(true).into_stream());

    let mut results = Vec::new();
    while let Some(res) = stream.next().await {
        results.push(res?);
    }

    assert_eq!(results.len(), 2);

    let dup = results
        .iter()
        .find(|r| r.is_duplicate())
        .expect("expected duplicate result");
    match dup {
        BulkUploadResult::Duplicate {
            path,
            existing_asset_id,
        } => {
            assert_eq!(path, &file1);
            assert_eq!(existing_asset_id, &Some(AssetId::from(existing_id)));
        }
        _ => unreachable!(),
    }

    let fresh = results
        .iter()
        .find(|r| r.is_uploaded())
        .expect("expected uploaded result");
    assert_eq!(fresh.clone().uploaded().unwrap().id, AssetId::from(fresh_id));

    Ok(())
}

#[tokio::test]
async fn upload_live_photo_orchestrates_video_upload_and_photo_linking() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    let dir = tempdir()?;
    let photo_path = dir.path().join("live.heic");
    let video_path = dir.path().join("live.mov");
    tokio::fs::write(&photo_path, b"heic-image-content").await?;
    tokio::fs::write(&video_path, b"mov-video-content").await?;

    let video_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000001").unwrap();
    let photo_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000002").unwrap();

    // 1. Mock first upload (video)
    Mock::given(method("POST"))
        .and(path("/assets"))
        .and(wiremock::matchers::body_string_contains("live.mov"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": video_id,
            "status": "created"
        })))
        .expect(1)
        .mount(&server)
        .await;

    // 2. Mock second upload (photo linked with livePhotoVideoId)
    Mock::given(method("POST"))
        .and(path("/assets"))
        .and(wiremock::matchers::body_string_contains("livePhotoVideoId"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": photo_id,
            "status": "created"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.upload_live_photo(&photo_path, &video_path).await?;
    assert_eq!(result.id, AssetId::from(photo_id));

    Ok(())
}

#[tokio::test]
async fn upload_with_sidecar_attaches_sidecar_multipart_part() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    let dir = tempdir()?;
    let photo_path = dir.path().join("photo.jpg");
    let sidecar_path = dir.path().join("photo.xmp");
    tokio::fs::write(&photo_path, b"photo-bytes").await?;
    tokio::fs::write(&sidecar_path, b"<xmp>metadata</xmp>").await?;

    let photo_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000099").unwrap();

    Mock::given(method("POST"))
        .and(path("/assets"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": photo_id,
            "status": "created"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let result = client.upload_with_sidecar(&photo_path, &sidecar_path).await?;
    assert_eq!(result.id, AssetId::from(photo_id));

    Ok(())
}

#[tokio::test]
async fn direct_page_paginator_paginates_raw_json_array() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    let mem1_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000101").unwrap();
    let mem2_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000102").unwrap();
    let mem3_id = uuid::Uuid::parse_str("00000000-0000-0000-0000-000000000103").unwrap();

    let memory_json = |id: uuid::Uuid| {
        serde_json::json!({
            "id": id,
            "ownerId": "00000000-0000-0000-0000-000000000001",
            "type": "on_this_day",
            "data": { "year": 2023 },
            "isSaved": false,
            "isTrashed": false,
            "assets": [],
            "createdAt": "2024-01-01T00:00:00.000Z",
            "updatedAt": "2024-01-01T00:00:00.000Z",
            "deletedAt": null,
            "memoryAt": "2023-01-01T00:00:00.000Z",
            "showAt": null,
            "seenAt": null
        })
    };

    // Page 1: 2 items (full size, triggers page 2 request)
    Mock::given(method("GET"))
        .and(path("/memories"))
        .and(query_param("page", "1"))
        .and(query_param("size", "2"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!([memory_json(mem1_id), memory_json(mem2_id)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    // Page 2: 1 item (less than size -> terminal page)
    Mock::given(method("GET"))
        .and(path("/memories"))
        .and(query_param("page", "2"))
        .and(query_param("size", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([memory_json(mem3_id)])))
        .expect(1)
        .mount(&server)
        .await;

    let mut paginator = pin!(client.memories().search_memories().size(2).into_paginator().pages());

    let mut total_pages = 0;
    let mut total_items = 0;
    while let Some(page) = paginator.next().await {
        let memories = page?;
        total_pages += 1;
        total_items += memories.len();
    }

    assert_eq!(total_pages, 2);
    assert_eq!(total_items, 3);

    Ok(())
}

#[tokio::test]
async fn upload_bulk_handles_rejected_action_without_uploading() -> Result<()> {
    let (client, server) = common::mock_client(0).await;

    let dir = tempdir()?;
    let corrupt_file = dir.path().join("corrupt.raw");
    tokio::fs::write(&corrupt_file, b"corrupted-file-bytes").await?;

    // Bulk upload check returns reject with unsupported_format
    Mock::given(method("POST"))
        .and(path("/assets/bulk-upload-check"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "results": [
                {
                    "id": "0",
                    "action": "reject",
                    "reason": "unsupported-format"
                }
            ]
        })))
        .expect(1)
        .mount(&server)
        .await;

    // POST /assets must NEVER be called (expect 0)
    Mock::given(method("POST"))
        .and(path("/assets"))
        .respond_with(ResponseTemplate::new(500))
        .expect(0)
        .mount(&server)
        .await;

    let items = vec![UploadOptions::new(&corrupt_file)];
    let mut stream = pin!(client.upload_bulk(items).check_duplicates(true).into_stream());

    let res = stream.next().await.expect("one result")?;
    assert!(res.is_rejected());
    assert!(!res.is_uploaded());
    assert!(!res.is_duplicate());

    match res {
        BulkUploadResult::Rejected { path, reason } => {
            assert_eq!(path, corrupt_file);
            assert!(matches!(
                reason,
                Some(immich_models::assets::AssetRejectReason::UnsupportedFormat)
            ));
        }
        _ => unreachable!(),
    }

    Ok(())
}

#[tokio::test]
async fn client_rejects_path_traversal_segments() {
    let (client, _server) = common::mock_client(0).await;
    let fake_id = AssetId::new(uuid::Uuid::new_v4());

    let err = client
        .assets()
        .get_asset_metadata_by_key(fake_id, "..")
        .await
        .unwrap_err();
    assert!(
        matches!(err, Error::Validation(ref msg) if msg.contains("invalid URL path parameter segment")),
        "expected validation error for traversal path, got: {err:?}"
    );
}

/// Accepts every file of a `bulk-upload-check`, whatever its size.
fn accept_all(request: &wiremock::Request) -> ResponseTemplate {
    let body: serde_json::Value = serde_json::from_slice(&request.body).expect("JSON body");
    let results: Vec<_> = body["assets"]
        .as_array()
        .expect("assets")
        .iter()
        .map(|asset| serde_json::json!({ "id": asset["id"], "action": "accept" }))
        .collect();
    ResponseTemplate::new(200).set_body_json(serde_json::json!({ "results": results }))
}

fn write_files(dir: &std::path::Path, count: usize) -> Vec<std::path::PathBuf> {
    (0..count)
        .map(|index| {
            let file = dir.join(format!("{index}.jpg"));
            std::fs::write(&file, index.to_string()).expect("write the file");
            file
        })
        .collect()
}

#[tokio::test]
async fn upload_bulk_uploads_the_first_files_before_reading_the_last_ones() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(path("/assets/bulk-upload-check"))
        .respond_with(accept_all)
        .mount(&server)
        .await;
    Mock::given(path("/assets"))
        .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({
            "id": "00000000-0000-0000-0000-000000000001", "status": "created"
        })))
        .mount(&server)
        .await;
    let dir = tempdir()?;
    let files = write_files(dir.path(), 350);

    // Counts the files taken from the list, which is lazy.
    let taken = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let counter = std::sync::Arc::clone(&taken);
    let items = files.iter().map(move |file| {
        counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        UploadOptions::new(file)
    });
    let mut stream = pin!(client.upload_bulk(items).into_stream());

    assert!(stream.next().await.expect("one result")?.is_uploaded());
    let taken_before_first_result = taken.load(std::sync::atomic::Ordering::SeqCst);
    assert!(taken_before_first_result < 350, "{taken_before_first_result}");

    let mut uploaded = 1;
    while let Some(result) = stream.next().await {
        assert!(result?.is_uploaded());
        uploaded += 1;
    }
    assert_eq!(uploaded, 350);
    let requests = server.received_requests().await.expect("recording enabled");
    let checks = requests.iter().filter(|r| r.url.path().ends_with("check")).count();
    assert_eq!(checks, 4);
    Ok(())
}

#[tokio::test]
async fn upload_bulk_stops_at_the_first_failed_check() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    Mock::given(path("/assets/bulk-upload-check"))
        .respond_with(ResponseTemplate::new(401))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempdir()?;
    let files = write_files(dir.path(), 250);

    let results: Vec<_> = client
        .upload_bulk(files.iter().map(|file| UploadOptions::new(file)))
        .into_stream()
        .collect()
        .await;

    assert_eq!(results.len(), 1);
    assert!(results[0].as_ref().is_err_and(Error::is_unauthorized), "{results:?}");
    Ok(())
}

#[tokio::test]
async fn upload_bulk_reports_a_duplicate_found_during_the_upload() -> Result<()> {
    let (client, server) = common::mock_client(0).await;
    let existing = uuid::Uuid::from_u128(1);
    Mock::given(path("/assets"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "id": existing, "status": "duplicate" })),
        )
        .mount(&server)
        .await;
    let dir = tempdir()?;
    let files = write_files(dir.path(), 1);

    let results: Vec<_> = client
        .upload_bulk([UploadOptions::new(&files[0])])
        .check_duplicates(false)
        .into_stream()
        .collect()
        .await;

    assert!(
        matches!(&results[..], [Ok(BulkUploadResult::Duplicate { path, existing_asset_id: Some(id) })]
            if *path == files[0] && *id == AssetId::from(existing)),
        "{results:?}"
    );
    Ok(())
}

#[tokio::test]
async fn upload_bulk_stream_can_move_to_another_thread() {
    fn assert_send<T: Send>(_: &T) {}
    let (client, _server) = common::mock_client(0).await;
    assert_send(&client.upload_bulk(Vec::<UploadOptions<'_>>::new()).into_stream());
}
