use bytes::Bytes;
use immich_rs::ByteStream;
use immich_rs::error::Result;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn byte_stream_metadata_and_consumption() -> Result<()> {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/media/download"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(b"hello binary world")
                .insert_header("Content-Type", "image/jpeg")
                .insert_header("Content-Disposition", r#"attachment; filename="vacation_2026.jpg""#),
        )
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/media/download", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    assert_eq!(stream.status(), reqwest::StatusCode::OK);
    assert_eq!(stream.content_type(), Some("image/jpeg"));
    assert_eq!(stream.content_length(), Some(18));
    assert_eq!(stream.filename().as_deref(), Some("vacation_2026.jpg"));

    let data = stream.bytes().await?;
    assert_eq!(&data[..], b"hello binary world");

    Ok(())
}

#[tokio::test]
async fn byte_stream_filename_rfc5987_percent_decoded() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/media/utf8"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"data").insert_header(
            "Content-Disposition",
            "attachment; filename*=UTF-8''my%20summer%20photo.png",
        ))
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/media/utf8", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    assert_eq!(stream.filename().as_deref(), Some("my summer photo.png"));
}

#[cfg(all(feature = "fs", not(target_arch = "wasm32")))]
#[tokio::test]
async fn byte_stream_save_to_path_streams_directly_to_disk() -> Result<()> {
    let server = MockServer::start().await;
    let payload = vec![0x42u8; 128 * 1024];

    Mock::given(method("GET"))
        .and(path("/download/large"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(payload.clone()))
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/download/large", server.uri())).await.unwrap();
    let mut stream = ByteStream::new(resp);

    let temp_dir = tempfile::tempdir().unwrap();
    let dest_file = temp_dir.path().join("nested").join("test_file.bin");

    let written = stream.save_to_path(&dest_file).await?;
    assert_eq!(written, 128 * 1024);

    let read_back = tokio::fs::read(&dest_file).await?;
    assert_eq!(read_back, payload);

    Ok(())
}

#[cfg(all(feature = "fs", not(target_arch = "wasm32")))]
#[tokio::test]
async fn byte_stream_into_async_read_reads_chunks() -> Result<()> {
    use tokio::io::AsyncReadExt;

    let server = MockServer::start().await;
    let payload = b"streaming async read chunk";

    Mock::given(method("GET"))
        .and(path("/download/read"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(payload.to_vec()))
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/download/read", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    let mut async_reader = stream.into_async_read();
    let mut buf = Vec::new();
    async_reader.read_to_end(&mut buf).await?;

    assert_eq!(&buf[..], payload);
    Ok(())
}

#[tokio::test]
async fn byte_stream_into_inner_returns_reqwest_response_before_poll() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/inner"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"inner payload"))
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/inner", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    let inner = stream.into_inner();
    assert!(inner.is_some());
    let bytes: Bytes = inner.unwrap().bytes().await.unwrap();
    assert_eq!(&bytes[..], b"inner payload");
}

#[tokio::test]
async fn byte_stream_into_inner_returns_none_after_consumption() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/consumed"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"consumed payload"))
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/consumed", server.uri())).await.unwrap();
    let mut stream = ByteStream::new(resp);

    // Consume first chunk
    let first_chunk = stream.next().await;
    assert!(first_chunk.is_some());

    // Once streaming begins, into_inner() must safely return None
    assert!(stream.into_inner().is_none());
}

#[tokio::test]
async fn byte_stream_filename_falls_back_to_ascii_when_rfc5987_is_absent() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/ascii-file"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(b"data")
                .insert_header("Content-Disposition", r#"inline; filename="photo_backup.png""#),
        )
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/ascii-file", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    assert_eq!(stream.filename().as_deref(), Some("photo_backup.png"));
}

#[tokio::test]
async fn byte_stream_filename_returns_none_for_missing_or_malformed_header() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/malformed"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_bytes(b"data")
                .insert_header("Content-Disposition", "inline; invalid-token"),
        )
        .mount(&server)
        .await;

    let resp = reqwest::get(format!("{}/malformed", server.uri())).await.unwrap();
    let stream = ByteStream::new(resp);

    assert_eq!(stream.filename(), None);
}

#[tokio::test]
async fn byte_stream_debug_hides_every_session_cookie_but_keeps_useful_headers() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/auth/login"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw("{}", "application/json")
                .append_header("set-cookie", "immich_access_token=hunter2; HttpOnly")
                .append_header("set-cookie", "immich_other=hunter2-bis"),
        )
        .mount(&server)
        .await;
    let client = immich_rs::ImmichClient::new(server.uri(), "k").unwrap();

    let stream = client.post("/auth/login").send().await.unwrap();
    let shown = format!("{stream:?} {:?}", stream.headers());
    assert!(
        shown.contains("set-cookie") && shown.contains("application/json"),
        "{shown}"
    );
    assert!(!shown.contains("hunter2"), "{shown}");
    assert_eq!(
        stream.headers().get("set-cookie").unwrap(),
        "immich_access_token=hunter2; HttpOnly"
    );

    let response = stream.into_inner().unwrap();
    assert!(!format!("{response:?}").contains("hunter2"), "{response:?}");
}

#[tokio::test]
async fn bytes_error_on_truncated_body_keeps_the_host_but_not_the_share_key() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let _ = socket.read(&mut [0; 4096]).await.unwrap();
        socket
            .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 100\r\n\r\nabc")
            .await
            .unwrap();
    });
    let client = immich_rs::ImmichClient::builder()
        .base_url(format!("http://{addr}"))
        .api_key("k")
        .max_retries(0)
        .build()
        .unwrap();

    let download = async {
        let stream = client.get("/x").query_param("key", "hunter2").await.unwrap();
        stream.bytes().await.unwrap_err()
    };
    let err = tokio::time::timeout(std::time::Duration::from_secs(10), download)
        .await
        .expect("the truncated body must fail, not hang");

    assert!(matches!(err, immich_rs::Error::Transport(_)), "{err:?}");
    assert!(err.to_string().contains(&format!("{addr}/x")), "{err}");
    assert!(!format!("{err} {err:?}").contains("hunter2"), "{err:?}");
}

#[tokio::test]
async fn filename_never_leads_outside_the_folder_it_is_joined_to() {
    for (header, expected) in [
        (r#"attachment; filename="../../.bashrc""#, Some(".bashrc")),
        ("attachment; filename*=UTF-8''..%2F..%2Fetc%2Fpasswd", Some("passwd")),
        (r#"attachment; filename="C:\Windows\evil.dll""#, Some("evil.dll")),
        ("attachment; filename*=UTF-8''..", None),
        ("attachment; filename*=UTF-8''photos%2F", None),
        ("attachment; filename=.", None),
    ] {
        let response = http::Response::builder()
            .header("Content-Disposition", header)
            .body(reqwest::Body::from(""))
            .unwrap();
        let stream = ByteStream::new(reqwest::Response::from(response));
        assert_eq!(stream.filename().as_deref(), expected, "{header}");
    }
}
