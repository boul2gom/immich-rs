Immich marks the `/uploads` routes as alpha: they can change in any version. `ImmichClient::upload_asset` stays
the normal way to upload a file.

The two required headers are RFC 9651 dictionaries, sent as you write them:
- `repr_digest` is `sha=:<base64>:`, the SHA-1 of the whole file, not of the part you send. The base64 encodes
  the 20 bytes of the hash, not the hexadecimal text that `calculate_bytes_checksum` returns.
- `x_immich_asset_data` needs `original-file-name`, `file-created-at` and `file-modified-at`. It also accepts
  `is-favorite` (`?1` or `?0`), `visibility`, `live-photo-video-id` and `i-cloud-id`. Text values are quoted, for
  example `live-photo-video-id="a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6"`. A name that is not ASCII is
  a display string, `%"..."`: each byte of its UTF-8 that is not printable ASCII, and each `%` and `"`, is
  written `%` and two lower-case hexadecimal digits.

To send the file in several parts, set `upload_complete("?0")` and `upload_length`, the size of the whole file.
The answer has the `upload_id` that `resume_upload` takes.

Interruptions and retries:
- Keep the first part small and save the `upload_id`. If `start_upload` is interrupted, the ID is lost, and calling it
  again for the same file restarts the upload from zero.
- Requests are retried automatically, so a `409` from `resume_upload` can mean that the server already has the part, or
  its beginning. Call `get_upload_status` and continue from its `offset`.
- For the same reason, a `duplicate` status on the last part can be this same upload: the `id` of the asset is then the
  `upload_id`.

```rust,no_run
# async fn example(client: &immich_rs::ImmichClient, first_part: Vec<u8>) -> Result<(), immich_rs::Error> {
// été.jpg
let asset_data = concat!(
    r#"original-file-name=%"%c3%a9t%c3%a9.jpg", "#,
    r#"file-created-at="2024-07-14T09:30:00Z", "#,
    r#"file-modified-at="2024-07-14T09:30:00Z", "#,
    "is-favorite=?1",
);
let started = client
    .assets()
    .uploads()
    .start_upload("sha=:qZk+NkcGgWq6PiVxeFDCbJzQ2J0=:", asset_data, first_part)
    .upload_complete("?0")
    .upload_length(8_000_000)
    .await?;
println!("{:?}", started.upload_id);
# Ok(())
# }
```
