<h2 align="center">📦 Strongly-typed OpenAPI data models for Immich</h2>

<div align="center">
  Generated Rust data types, request/response DTOs, and schemas strictly derived from the official <a href="https://immich.app/">Immich</a> OpenAPI specification.<br>
  Completely decoupled from network and HTTP clients — built purely with Serde, Chrono, and Uuid.
</div>

<br>
<div align="center">⚠️ Part of the <a href="https://github.com/boul2gom/immich-rs">immich-rs</a> workspace. Published independently on <a href="https://crates.io/crates/immich-models">crates.io</a>.</div>
<br>

<div align="center">
  <a href="https://docs.rs/immich-models">Documentation</a>
  ·
  <a href="https://github.com/boul2gom/immich-rs/issues/new/choose">Report a Bug</a>
  ·
  <a href="https://github.com/boul2gom/immich-rs/discussions/new?category=ideas">Request a Feature</a>
  ·
  <a href="https://github.com/boul2gom/immich-rs/discussions">Discussions</a>
</div>

---

<p align="center">
  <a href="https://github.com/boul2gom/immich-rs/actions/workflows/ci-dev.yml">
    <img src="https://img.shields.io/github/actions/workflow/status/boul2gom/immich-rs/ci-dev.yml?branch=main&label=CI&logo=github" alt="CI"/>
  </a>
  <a href="https://crates.io/crates/immich-models">
    <img src="https://img.shields.io/crates/v/immich-models?label=Release&logo=rust" alt="Release"/>
  </a>
  <a href="https://docs.rs/immich-models">
    <img src="https://img.shields.io/docsrs/immich-models?label=docs.rs&logo=docs.rs" alt="Documentation"/>
  </a>
  <a href="https://crates.io/crates/immich-models">
    <img src="https://img.shields.io/crates/d/immich-models?label=Downloads&logo=rust" alt="Downloads"/>
  </a>
</p>
<p align="center">
  <a href="https://github.com/boul2gom/immich-rs#-license--acknowledgements">
    <img src="https://img.shields.io/badge/License-MIT%20OR%20Apache--2.0-green" alt="License">
  </a>
  <a href="https://github.com/boul2gom/immich-rs/stargazers">
    <img src="https://img.shields.io/github/stars/boul2gom/immich-rs?label=Stars&logo=github" alt="Stars">
  </a>
  <a href="https://webassembly.org/">
    <img src="https://img.shields.io/badge/WASM-browser%20ready-purple?logo=webassembly" alt="WASM Ready">
  </a>
</p>

---

## 💭 Why `immich-models`?

If you are:
- Building an Immich webhook handler, event consumer, or custom integration.
- Writing a custom HTTP client (e.g. using `reqwest`, `surf`, `hyper`, or `ureq`).
- Processing Immich database exports, sync tools, or backup verification scripts.

You do **not** need the full `immich-rs` client and its async network dependencies. `immich-models` provides purely the type definitions, JSON serialization/deserialization logic, and strongly typed ID wrappers:
- **22 `#[repr(transparent)]` Domain IDs**: Compile-time prevention of entity ID mixups (`AssetId`, `AlbumId`, `UserId`, `TagId`, etc.).
- **Lossless Forward Compatibility**: Unknown enum variants from newer Immich servers deserialize into `Unknown(String)` instead of panicking, and `#[non_exhaustive]` protects against upstream schema additions.
- **Ergonomic DTO Builders**: Request DTOs include `new(...)` constructors for required fields and fluent builder methods for optional fields.

Targeted Immich version: **`v4.0.1`** (accessible at runtime via `immich_models::TARGET_IMMICH_VERSION`). For another Immich version, see the [compatibility table](https://github.com/boul2gom/immich-rs#-compatibility).

---

## 📥 Installation

Add `immich-models` to your `Cargo.toml`:

```toml
[dependencies]
immich-models = "3.1.1"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
```

Requires **Rust 1.89** or newer (minimum supported Rust version, MSRV).

---

## 🚀 Quickstart

### Deserializing an API Response

```rust
use immich_models::assets::AssetResponseDTO;

fn main() -> Result<(), serde_json::Error> {
    let json_data = r#"{
        "id": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
        "ownerId": "3fa85f64-5717-4562-b3fc-2c963f66afa6",
        "type": "IMAGE",
        "originalPath": "upload/library/admin/IMG_1234.jpg",
        "originalFileName": "IMG_1234",
        "checksum": "2jmj7l5rSw0yVb/vlWAYkK/YBwk=",
        "visibility": "timeline",
        "thumbhash": null,
        "fileCreatedAt": "2024-01-01T12:00:00.000Z",
        "fileModifiedAt": "2024-01-01T12:00:00.000Z",
        "localDateTime": "2024-01-01T12:00:00.000Z",
        "createdAt": "2024-01-01T12:00:00.000Z",
        "updatedAt": "2024-01-01T12:00:00.000Z",
        "isFavorite": false,
        "isArchived": false,
        "isTrashed": false,
        "isOffline": false,
        "isEdited": false,
        "hasMetadata": true,
        "width": 4032,
        "height": 3024,
        "duration": null
    }"#;

    let asset: AssetResponseDTO = serde_json::from_str(json_data)?;
    println!("Asset ID: {}, Type: {:?}", asset.id, asset.type_);

    Ok(())
}
```

### Building Request DTOs

Request DTOs provide `new(...)` constructors for required fields and fluent builder methods for optional fields:

```rust
use immich_models::albums::CreateAlbumDTO;
use immich_models::id::AssetId;
use uuid::Uuid;

let asset_id = AssetId::new(Uuid::new_v4());
let create_album = CreateAlbumDTO::new("Summer Trip")
    .description("Photos from Italy")
    .asset_ids([asset_id]);

assert_eq!(create_album.album_name, "Summer Trip");
```

When an optional field also accepts `null`, `x_null()` sends an explicit `null`, which clears the value in an update. `set_x(None)` leaves the field out of the request:

```rust
use immich_models::shared_links::SharedLinkEditDTO;

let edit = SharedLinkEditDTO::new().password_null();
assert_eq!(serde_json::to_string(&edit).unwrap(), r#"{"password":null}"#);
```

### Strongly-Typed IDs

`immich-models` provides 22 typed newtypes for IDs (re-exported at the crate root and in `immich_models::id`) to prevent confusing different entities:

```rust
use immich_models::id::{AlbumId, AssetId, UserId};
use uuid::Uuid;

let asset_id = AssetId::new(Uuid::new_v4());
let album_id = AlbumId::from(Uuid::new_v4());
let user_id = UserId::from(Uuid::new_v4());

// Display, Deref<Target = Uuid>, and Serde implementations work transparently:
println!("Asset ID: {asset_id}, Album ID: {album_id}, User ID: {user_id}");
```

---

## 📂 Model Modules

`immich-models` organizes schemas into domain-specific modules matching the Immich endpoints:

| Module | Schema Coverage |
|---|---|
| `activities` | Activity feed, comments, reactions |
| `admin` | Admin operations (`database`, `maintenance`, `notifications`) |
| `albums` | Album metadata, asset mapping, user sharing |
| `api_keys` | API keys, secret hashing, permissions |
| `assets` | Upload DTOs, metadata, jobs, EXIF data, and submodules (`downloads`, `faces`, `files`, `stacks`, `uploads`) |
| `authentication` | Login credentials, auth tokens, OAuth, PIN codes, logout requests, and the `passkeys` submodule |
| `clusters` | People and face cluster groups |
| `common` | Shared enums, bulk ID responses, transcoding, permissions, and media types |
| `duplicates` | Duplicate asset detection and resolution |
| `id` | 22 `#[repr(transparent)]` entity identifier newtypes (`AssetId`, `AlbumId`, `UserId`, etc.) |
| `jobs` | Job statuses, command queues, job parameters |
| `libraries` | Storage libraries, scanning options |
| `map` | Geo-reverse coding, markers, map bounds |
| `memories` | Time-based memories and highlights |
| `notifications` | In-app notifications and alerts |
| `partners` | Partner sharing and permissions |
| `people` | Person recognition, face crops, naming, merging |
| `plugins` | Server plugins and integrations |
| `queues` | Background task queues |
| `search` | Search filters, vector smart search, exploration |
| `server` | Server configuration, stats, version, ping |
| `sessions` | Active sessions and devices |
| `shared_links` | Public and password-protected sharing links |
| `sync` | Delta sync tokens, mobile sync state |
| `system` | System configuration (`config` sub-tree) and server state (`metadata`) |
| `tags` | Custom tags and entity tags |
| `timeline` | Bucket timeline, month/year aggregations |
| `trash` | Soft deletion and trash cleanup |
| `users` | User profiles, preferences, quotas, and admin user management (`admin`) |
| `workflows` | Workflow definitions and triggers |

---

## 🛠️ Code Generation & Synchronization

All models in this crate are generated automatically from Immich's official `OpenAPI` specification.

To regenerate or sync with a new Immich release, use the `xtask` CLI within the `immich-rs` workspace:

```bash
# Fetch latest OpenAPI spec from Immich upstream and regenerate models & client:
cargo xtask generate

# Regenerate offline from the local open-api/immich-openapi-specs.json file:
cargo xtask generate --offline
```

---

## 🤝 Contributing

Contributions are welcome! Please feel free to open an issue or submit a Pull Request on the main repository: [https://github.com/boul2gom/immich-rs](https://github.com/boul2gom/immich-rs).

---

## 📄 License

Licensed under either of:

* Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/boul2gom/immich-rs/blob/main/LICENSE-APACHE))
* MIT license ([LICENSE-MIT](https://github.com/boul2gom/immich-rs/blob/main/LICENSE-MIT))

at your option.
