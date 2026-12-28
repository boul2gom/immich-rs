# Changelog

All notable changes to `immich-rs` and `immich-models` are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security
- **The API key could reach another server**: a redirect to another server carried the `x-api-key` header along. Such a redirect is now refused with the new `Error::Redirect`. A redirect from `http` to `https` on the same host still works.

### Changed
- **A `POST` or a `PATCH` is no longer retried after a timeout or a `504`**, because Immich may already have processed it. `Error::is_retryable()` is `false` for these errors. File uploads are still sent again, since Immich recognizes a file it already has.
- **A redirect that would turn a `POST` into a `GET` fails** with `Error::Redirect`, instead of sending another request than yours.
- **Bulk uploads start sooner**: files are checked in batches of 100, so the first uploads no longer wait for the whole library to be read. If a check fails, the stream ends with its error.
- **`BulkUploadResult::Duplicate` covers every duplicate**, including those that Immich only finds during the upload.
- **Uploads use less memory**: a file already in memory is no longer copied.

### Fixed
- **Cut connections**: a request that is safe to repeat, or a file upload, is sent again.
- **Downloads to the same file**: two of them no longer write to the same temporary file.
- **`ByteStream::filename`** only returns a file name, never a path.
- **File names that are not UTF-8** keep their extension when uploaded.
- **Large error answers**: an error keeps 64 KiB of the answer at most.
- **Timeouts** now apply on WASM.
- **`upload_bulk` in a spawned task**: its stream is now `Send`.

## [3.1.1] - 2026-12-28

### Changed
- **Rust 1.89 is enough**: both crates now declare it as their minimum supported version (MSRV). `immich-rs` needed Rust 1.98 before.

## [3.1.0] - 2026-12-27

### Changed
- **Secrets are wrapped in `Redact`**: passwords, tokens and other secrets of the models print as `[REDACTED]`, and are read with `.expose()`.

## [3.0.0] - 2026-12-27

This version targets Immich `v4.0.1`. To keep using an Immich v3 server, stay on `2.x`: the README has a [compatibility table](README.md#-compatibility).

### Added
- **Resumable uploads**: `client.assets().uploads()` gives access to the `/uploads` routes, with the new `UploadId`. The calls that Immich answers with headers return an `UploadResponse`: the upload ID, the offset, the limits, and the asset once the upload is complete. Immich marks these routes as alpha, so `upload_asset` stays the normal way to upload.
- **Other new v4 routes**: one-time login codes (`create_auth_code`, `exchange_auth_code`), Apprise notifications (`get_apprise_tags`, `send_test_apprise_admin`), notification and storage template previews, the source of each setting (`get_admin_config_fields`), album contributions, and tags of several assets at once (`query_tags_for_assets`, `bulk_untag_assets`).
- **New fields**: pinned albums (`AlbumResponseDTO::is_pinned`, `UpdateAlbumDTO::is_pinned`), `SmartSearchDTO::cursor`, and `has_coordinates` on the timeline requests.

### Changed
- **Breaking: fields the server can return as `null` are `Option<String>`.** Immich v4 still sends empty strings for most of them, and announces `null` instead for v5.
  - `name`: `UserResponseDTO`, `UserAdminResponseDTO`, `PeopleUserResponseDTO`, `PartnerResponseDTO`, `LoginResponseDTO`, `PersonResponseDTO`, `PersonOtherResponseDTO`;
  - `profile_image_path`: the same user, partner and login types; `thumbnail_path`: `PersonResponseDTO`;
  - `description`: `AlbumResponseDTO`; `oauth_id`: `UserAdminResponseDTO`;
  - `device_os` and `device_type`: `SessionResponseDTO`, `SessionCreateResponseDTO`.

  ```rust
  // Before
  println!("{}", person.name);
  // After
  println!("{}", person.name.unwrap_or_default());
  ```

- **Breaking: these request fields accept `null`, so they are `Option<Option<String>>`**: `name` in `PersonCreateDTO`, `PersonUpdateDTO`, `PeopleUpdateItem`, `UserUpdateMeDTO` and `UserAdminUpdateDTO`; `description` in `UpdateAssetDTO` and `AssetBulkUpdateDTO`; `device_os` and `device_type` in `SessionCreateDTO`. The setters keep their meaning, and `x_null()` clears the value. Prefer it to an empty string, which Immich v5 will refuse.

  ```rust
  // Before
  update.description = Some("Sunset".to_string());
  let update = UpdateAssetDTO::new().description("");
  // After
  update.description = Some(Some("Sunset".to_string()));
  let update = UpdateAssetDTO::new().description_null();
  ```

- **Breaking: accounts are created without a name in the constructor.** The name can be `null`, and `UserAdminCreateDTO::password` is optional because an OAuth server does not need one.

  ```rust
  // Before
  SignUpDTO::new("me@example.com", "Me", "password");
  UserAdminCreateDTO::new("me@example.com", "Me", "password");
  // After
  SignUpDTO::new("me@example.com", "password").name("Me");
  UserAdminCreateDTO::new("me@example.com").name("Me").password("password");
  ```

- **Breaking: shared links refuse uploads by default.** Immich used to allow them when `allow_upload` was not set. **Check the links you create for others to upload to**, as they compile as before. `SharedLinkCreateDTO::allow_upload` is now a `bool`, and its `set_allow_upload` method is gone.

  ```rust
  // Before: uploads allowed
  let link = SharedLinkCreateDTO::new(SharedLinkType::Album).album_id(album_id);
  // After
  let link = SharedLinkCreateDTO::new(SharedLinkType::Album).album_id(album_id).allow_upload(true);
  ```

- **Breaking: passkeys moved.** Their routes were in `client.common()`, which no longer exists, and their types in `models::common`. They take a `PasskeyId` instead of a `Uuid`.

  ```rust
  // Before
  use immich_rs::models::common::PasskeyUpdateDTO;
  client.common().search_passkeys().await?;
  // After
  use immich_rs::models::authentication::passkeys::PasskeyUpdateDTO;
  client.authentication().passkeys().search_passkeys().await?;
  ```

- **Breaking: album members are named by a `UserId`** in `remove_user_from_album` and `update_album_user`. Immich no longer accepts `"me"`: give your own ID to leave an album.

  ```rust
  // Before
  client.albums().remove_user_from_album(album_id, "me").await?;
  // After
  let me = client.users().get_my_user().await?;
  client.albums().remove_user_from_album(album_id, me.id).await?;
  ```

- **Breaking: `new()` takes other arguments when the required fields of a type change.** Besides the types above:
  - new arguments: `UserPreferencesResponseDTO` (`apprise_notifications`, second), `UserConfigNotificationsDTO` and `AdminConfigNotificationsDTO` (`apprise`, first), `AdminConfigGeneratedImageDTO` and `AdminConfigGeneratedFullsizeImageDTO` (`effort`, first), `AdminConfigNightlyTasksDTO` (`remove_stale_uploads`), `AdminConfigDTO` (`upload`) and `AlbumResponseDTO` (`is_pinned`);
  - fewer arguments: `ServerFeaturesDTO` (`backups`), `SearchResponseDTO` (`albums`) and `SearchAssetResponseDTO` (`facets` and `total`).

  A configuration read from the server and sent back needs no change.
- **Updates are sent with `PATCH` instead of `PUT`**: `update_api_key`, `update_asset`, `update_assets`, `update_library`, `update_memory`, `update_my_preferences`, `update_my_user`, `update_person`, `update_session`, `update_stack`, `update_tag`, `update_user_admin`, `update_user_preferences_admin` and `update_workflow`. `PATCH` is not idempotent, so these calls are no longer retried after a `500`. They still are after a `429`, `502`, `503` or `504`.
- **Stricter server checks**: Immich refuses an empty password for an account, and a birth date that is not `YYYY-MM-DD`. `birth_date` already has that format; only requests written by hand are concerned.
- **An empty password leaves a shared link unprotected.** Immich accepts `password("")` when you create or edit a link, and anyone with the link can then open it. **Check that the password is not empty before you send it.** To remove a password on purpose, use `password_null()`.

### Deprecated
- **Replaced by Immich v4**: `get_storage_template_options` by `get_admin_storage_template_options`, and `get_notification_template_admin` by `preview_notification_template_admin`, which takes an `EmailTemplate` and returns the HTML as a `ByteStream`.

### Removed
- **Breaking: what Immich v4 no longer has**:
  - `UserUpdateMeDTO::password`: use `change_password`, which asks for the current password;
  - `AssetMediaSize::Original`: use `download_asset`;
  - `create_partner_deprecated`: use `create_partner`;
  - `SearchResponseDTO::albums`, `SearchAssetResponseDTO::facets` and `SearchAssetResponseDTO::total`, with `SearchAlbumResponseDTO`, `SearchFacetResponseDTO` and `SearchFacetCountResponseDTO`. `search_asset_statistics` gives a total;
  - `AssetResponseDTO::resized`, `ServerFeaturesDTO::backups` and `AdminConfigBackupsDTO::beta`;
  - `JobName::LibrarySyncAssets`, `JobName::LibraryScanAssetsQueueAll` and `QueueJobStatus::Paused`;
  - `SyncRequestType::AlbumsV1`, `AlbumAssetsV1`, `AssetsV1`, `AssetFacesV1` and `PartnerAssetsV1`: use the `V2` or `V3` value.

  ```rust
  // Before
  client.users().update_my_user(UserUpdateMeDTO::new().password("new")).await?;
  client.assets().view_asset(id).size(AssetMediaSize::Original).await?;
  // After
  client.authentication().change_password(ChangePasswordDTO::new("new", "current")).await?;
  client.assets().download_asset(id).await?;
  ```

- **Breaking: the device fields of an upload.** `device_id` and `device_asset_id` are gone from `UploadOptions` and `UploadBytesOptions`: Immich no longer reads them, and the SDK no longer sends them. Remove the calls, they have no replacement.

  ```rust
  // Before
  UploadOptions::new(path).device_id("my-app").device_asset_id("photo-1");
  // After
  UploadOptions::new(path);
  ```

### Fixed
- **Smart search pagination**: `search_smart(...).into_paginator()` follows the server's `nextCursor`, as `search_assets` does, and falls back to `nextPage` when there is none.
- **Correlation ID of an error**: `Error::correlation_id()` reads the `X-Correlation-ID` header, where Immich sends it. It used to look only in the body, so it was always `None`.

### Security
- **More secrets hidden in `Debug`**: one-time login codes, Apprise URLs (they contain tokens) and configuration ID, and the values returned by `get_admin_config_fields`. The builders that send raw bytes print their length.

## [2.0.0] - 2026-12-25

### Added
- **Sending an explicit `null`**: every optional and nullable field of a request DTO has an `x_null()` method. Immich does not treat an absent field and a `null` field the same way, so this makes it possible to remove the password of a shared link, or to search for unrated photos.

  ```rust
  use immich_rs::models::search::{MetadataSearchDTO, NumberFilterNullable, SearchFilter};
  use immich_rs::models::shared_links::SharedLinkEditDTO;

  let edit = SharedLinkEditDTO::new().password_null().expires_at_null();
  let filter = SearchFilter::new().rating(NumberFilterNullable::new().eq_null());
  let unrated = MetadataSearchDTO::new().filter(filter);
  ```

- **Named integer enum values**: `HlsVideoResolution::VALUE_1080`, `ServerFeatureLevel::PASSKEYS`, and so on.
- **Current `@immich/cli` files (`cli-config`)**: `auth.yml` is also read when it stores the API key under `key`.

### Changed
- **Breaking: optional and nullable request fields are `Option<Option<T>>`.** `None` leaves the field out, `Some(None)` sends `null`. The setters keep their meaning: `set_x(None)` still leaves the field out. Only code that reads or assigns the public fields has to change.

  ```rust
  // Before
  edit.password = Some("secret".to_string());
  // After
  edit.password = Some(Some("secret".to_string()));
  // Or, unchanged
  let edit = edit.password("secret");
  ```

- **Breaking: a request DTO deserialized from JSON sends its `null` values again.** An explicit `null` in the JSON used to be dropped. It is now kept and sent, so it can clear the value on the server. Remove the field from the JSON to leave the value alone.
- **Breaking: an empty list in an update is sent.** It used to be left out of the request, so the call changed nothing. **Check calls that may pass an empty list**, as they compile as before:
  - `UpdateLibraryDTO::exclusion_patterns`, `UpdateLibraryDTO::import_paths` and `WorkflowUpdateDTO::steps`: Immich clears the list;
  - `ApiKeyUpdateDTO::permissions`: Immich answers with an error and the key keeps its permissions, because a key needs at least one;
  - `PeopleUsersUpsertDTO::person_ids`: the list names the people to share, it is not a stored value, so an empty one is not a way to stop sharing.

  These public fields are now `Option<Vec<T>>`: code that assigns them directly has to wrap the value in `Some`.

  ```rust
  // Before: ignored. After: removes every exclusion pattern.
  let update = UpdateLibraryDTO::new().exclusion_patterns(Vec::<String>::new());
  // Leaves the patterns alone, before and after.
  let update = UpdateLibraryDTO::new();

  // Before
  update.import_paths = vec!["/photos".to_string()];
  // After
  update.import_paths = Some(vec!["/photos".to_string()]);
  ```

- **Breaking: integers the server can return are `i64`, without bounds.** This covers `ExifResponseDTO::rating`, `CropParameters`, `PeopleResponse::minimum_faces`, `WorkflowLogEntryLastStep::index` and the `AdminConfig*` and `UserConfig*` settings, all `NonZeroU64` before, and `AdminConfigSmtpTransportDTO::port`, which was `u16`. The server now checks the range of the values you send. Fields used only in requests, such as `MetadataSearchDTO::rating`, keep their strict type.

  ```rust
  // Before
  let stars: Option<u64> = exif.rating.map(NonZeroU64::get);
  // After: `-1` is a rejected photo
  let stars: Option<i64> = exif.rating;
  ```

- **Breaking: integer enums accept any value.** `HlsVideoResolution` and `ServerFeatureLevel` implement `From<i64>` instead of a fallible conversion, and parsing one from text fails with `ParseIntError`.

  ```rust
  // Before
  let resolution = HlsVideoResolution::try_from(1080_i64)?;
  // After
  let resolution = HlsVideoResolution::VALUE_1080; // or HlsVideoResolution::from(1080)
  ```

- **Breaking: face endpoints take the ID the server expects.** `get_faces` takes an `AssetId` and `reassign_faces_by_id` a `PersonId`, instead of a `FaceId`. `delete_face` still takes a `FaceId`.

  ```rust
  // Before
  client.assets().faces().get_faces(FaceId::from(asset_id.into_inner())).await?;
  // After
  client.assets().faces().get_faces(asset_id).await?;
  ```

- **Breaking: a broken configuration file is an error (`cli-config`).** `ImmichClient::from_env_or_config()` stops at a file that is unreadable or malformed, and names it, even if a later source is valid. A file that is missing or has no credentials is still skipped.
- **Live events use the client's TLS settings and default headers (`socketio`)**: root certificates, client identity, `danger_accept_invalid_certs`, `default_headers` and credentials in the base URL. The Socket.IO library limits what works: `subscribe_events()` returns `Error::Validation` for certificates given as `reqwest` objects and for private keys that are not unencrypted `PKCS#8`.
- **Dropping an `EventSubscription` closes its connection (`socketio`)**. Keep the subscription alive for as long as you need events.

### Fixed
- **Ratings of `-1`**: reading a rejected photo no longer fails. An unexpected integer in a response no longer makes the whole response unreadable.
- **Live events (`socketio`)**:
  - connect to the endpoint Immich really serves, over WebSocket, including under a sub-path;
  - `ServerEvent::ConfigUpdate` is received, for the event `on_config_update`; its value is `null`, because Immich sends no data with it. The SDK used to wait for `on_config`, which Immich does not send: an event of that name now arrives as `ServerEvent::Other`;
  - the stream ends with `None` when the server disconnects the client, for example when it refuses the API key, instead of waiting forever;
  - connection errors give their cause;
  - reconnection attempts stay spaced out during a long outage.
- **Memory pagination**: `search_memories().into_paginator()` ends after the first page when no `size` is set. It used to repeat that page forever.
- **Configuration discovery (`cli-config`)**: an `immich-go` file without credentials no longer hides the next one.
- **Model documentation**: the types shown are those of the fields.
- **`export_album` example**: exports every page, and an album name can no longer write outside the destination folder.
- **`cleanup_duplicates` example**: the kept photo keeps its favorite flag and its rejected rating, and the run stops when the server refuses a group.
- **`live_events` example**: exits with an error when the server ends the stream.

### Security
- **Secrets are no longer printed**: `Debug` shows `[REDACTED]` for passwords, PIN codes, tokens, OAuth secrets, license keys, and shared link keys and slugs, in models and request builders. The type of the fields does not change.
- **Headers**: the values of `default_headers`, of per-request headers and of `Set-Cookie` in a `ByteStream` are hidden in `Debug`.
- **URLs**: credentials in the base URL are hidden in `Debug`, and `Error::Transport` keeps neither credentials nor query parameters, so a shared link key no longer reaches the retry logs.
- **Configuration errors (`cli-config`)**: a parse error gives the file, and the position when known, but no longer quotes the content, which can hold the API key.
- **Known limit (`socketio`)**: at `TRACE` level, the logs of the underlying WebSocket library include the request headers, API key included. Do not enable that level for `tungstenite` where logs are kept or shared.

## [1.1.0] - 2026-11-03

### Changed
- **Upgraded `typify` to `0.8.0`**: Stripped redundant `deserialize_with` attributes on nullable `Option<T>` fields and updated OpenAPI codegen snapshots.
- **Synced `OpenAPI` specifications**: Updated generated models and client bindings.

## [1.0.0] - 2026-10-31

### Added
- **Seamless stream pagination (`PaginationStream`)**: Concrete, `Unpin` stream wrapping paginated results with inherent `.try_next().await?` and `.collect().await?` methods, removing the need for `futures_util::StreamExt` imports or `tokio::pin!`.
- **Unified binary streaming (`ByteStream`)**: Opaque response stream for all binary payloads (`view_asset`, `download_archive`, `download_database_backup`), providing RFC 5987 / RFC 6266 filename resolution, atomic `.save_to_path(&path).await`, `.bytes().await`, and `.into_async_read()`, eliminating direct `reqwest` SemVer leakage in public signatures.
- **Low-level HTTP escape hatch**: Generic raw request dispatch via `client.request()`, `client.get()`, `post()`, `put()`, `patch()`, `delete()`, running through authentication, retry policies, and rate limiters with `.send()` and `.send_json::<T>()`.
- **Live authentication & dynamic token rotation**: Atomic lock-free auth updates via `ArcSwap<Auth>` (`client.set_bearer_token()`, `client.set_api_key()`) and streamlined login helpers (`ImmichClient::login_to()`, `client.login()`).
- **CLI configuration auto-discovery (`cli-config` feature)**: Automatic credentials resolution from official `@immich/cli` (`auth.yml`), `immich-go` (`immich-go.toml`, `.yaml`, `.json`), or environment variables with cascaded fallback (`ImmichClient::from_env_or_config()`).
- **Zero-network test mock utilities (`test-util` feature)**: In-memory client support (`ImmichClientBuilder::connector()`) and high-level mock helper (`test_util::mock_client()`) for fast unit and integration testing without network sockets.
- **End-to-end strongly typed IDs**: `AssetId`, `AlbumId`, `UserId`, `PersonId`, `TagId`, `LibraryId`, and all domain identifiers (`#[repr(transparent)]`) are now used directly across `immich-models` DTOs and `immich-rs` endpoints (`impl Into<AssetId>`).
- **Lossless forward-compatible enums**: Generated string enums now feature `Unknown(String)` with lossless round-trip `Serialize`/`Deserialize` (`GET -> PUT` safe against newer Immich servers), plus `#[serde(untagged)] Unknown(serde_json::Value)` fallbacks on `oneOf` unions and `#[non_exhaustive]` on generated structs and enums.
- **Nested sub-client hierarchy**: Clean domain grouping for sub-APIs (`client.users().admin()`, `client.assets().faces()`, `client.assets().stacks()`, `client.assets().downloads()`, `client.assets().files()`, `client.system().config()`, `client.system().metadata()`, `client.admin().database()`, `client.admin().maintenance()`, `client.admin().notifications()`).
- **First-class WebAssembly (`wasm32-unknown-unknown`) support**: Works out of the box even with default features enabled; retries, token-bucket rate limiting, and OpenTelemetry latency metrics run natively in browsers via `web-time` and `gloo-timers`.
- **Idempotence-aware HTTP retry policy**: Retries `429 | 502 | 503 | 504` across replayable requests and `500` exclusively on idempotent HTTP methods (`GET`, `HEAD`, `PUT`, `DELETE`, `OPTIONS`, `TRACE`), supports RFC 9110 HTTP-date `Retry-After` headers, and retries `upload_asset_bytes`.
- **Bulk upload server rejections**: Added `BulkUploadResult::Rejected { path, reason }` so non-duplicate rejections (e.g., `UnsupportedFormat`) are reported cleanly instead of uploading rejected files, alongside concurrent SHA-1 checksum calculation.
- **`application/x-www-form-urlencoded` endpoint support**: Repaired `POST /oauth/backchannel-logout` (`client.authentication().logout_o_auth(...)`).
- **Socket.IO enhancements**: Wildcard `on_any` routing for `ServerEvent::Other`, `Auth::Bearer` opening header support, `futures_core::Stream` implementation on `EventSubscription`, and dedicated `Error::SocketIo` variant.

### Changed
- **Dual license**: Relicensed under permissive **`MIT OR Apache-2.0`**.
- **Consistent OpenAPI acronym naming**: Standardized generated type names (`DTO`, `EXIF`, `OAuth`).
- **Encapsulated request builders**: Request builder fields are now private, accept owned request body DTOs (`impl Into<BodyDTO>`), and accept `impl IntoIterator<Item = impl Into<T>>` on list parameters.
- **Zero `regex` runtime dependency in `immich-models`**: Removed client-side regex validation during server JSON deserialization, shrinking WASM bundle size and preventing crashes on self-hosted non-RFC values (e.g., `admin@localhost`).

### Fixed
- **Tokio multi-threaded `tracing` span safety**: Replaced `span.enter()` across `.await` points with `.instrument(span)`.
- **REST URL path-segment safety**: Prevented `.` and `..` path parameters from collapsing URL segments via `Url::path_segments_mut`.
- **Header validation in `RequestConfig`**: Invalid header names or values now return `Error::Validation` instead of being silently dropped.
- **Search paginator state preservation**: `SearchAssetsPaginator` and `SearchSmartPaginator` now preserve `key`, `slug`, and per-request `RequestConfig` across all pages.
- **SemVer pre-release compatibility parsing**: Pre-release tags (e.g., `v2.0.0-rc.1`) are parsed accurately and unparsable versions return `Compatibility::Unparsable` instead of `Compatible`.

## [0.1.0] - 2026-10-23

### Added
- Initial release of `immich-rs` and `immich-models` targeting Immich `v3.3.5`.
