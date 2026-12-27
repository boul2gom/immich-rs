#![cfg(all(feature = "fs", not(target_arch = "wasm32")))]
#![allow(deprecated, clippy::print_stderr)]

use std::pin::pin;
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::StreamExt;
use immich_models::activities::{ActivityCreateDTO, ReactionLevel, ReactionType};
use immich_models::albums::{AddUsersDTO, AlbumUserAddDTO, AlbumUserRole, BulkIdsDTO, CreateAlbumDTO};
use immich_models::api_keys::{ApiKeyCreateDTO, ApiKeyUpdateDTO, Permission};
use immich_models::assets::downloads::DownloadInfoDTO;
use immich_models::assets::stacks::StackCreateDTO;
use immich_models::assets::{
    AssetBulkDeleteDTO, AssetBulkUploadCheckDTO, AssetBulkUploadCheckItem, AssetCopyDTO, AssetMediaStatus,
    UpdateAssetDTO,
};
use immich_models::authentication::{LoginCredentialDTO, SignUpDTO};
use immich_models::id::AssetId;
use immich_models::libraries::{CreateLibraryDTO, UpdateLibraryDTO};
use immich_models::memories::{MemoryCreateDTO, MemoryDataDTO, MemoryType};
use immich_models::partners::PartnerCreateDTO;
use immich_models::people::PersonCreateDTO;
use immich_models::plugins::WorkflowTrigger;
use immich_models::search::{MetadataSearchDTO, NumberFilterNullable, RandomSearchDTO, SearchFilter};
use immich_models::shared_links::{SharedLinkCreateDTO, SharedLinkEditDTO, SharedLinkType};
use immich_models::tags::TagCreateDTO;
use immich_models::users::admin::UserAdminCreateDTO;
use immich_models::workflows::{WorkflowCreateDTO, WorkflowStepDTO, WorkflowUpdateDTO};
use immich_rs::{ImmichClient, UploadOptions, calculate_file_checksum};
use pretty_assertions::assert_eq;
use tempfile::tempdir;
use testcontainers::core::{IntoContainerPort, WaitFor};
use testcontainers::runners::AsyncRunner;
use testcontainers::{GenericImage, ImageExt};

// ─── Docker network ───────────────────────────────────────────────────────────

/// A unique Docker user-defined bridge network shared by all containers.
/// Docker DNS resolves container names within this network — no IP hacks needed.
struct TestNetwork {
    name: String,
}

impl TestNetwork {
    fn create() -> Result<Self> {
        let name = format!("immich-e2e-{}", &uuid::Uuid::new_v4().to_string()[..8]);
        let status = Command::new("docker")
            .args(["network", "create", "--driver", "bridge", &name])
            .status()
            .context("docker network create")?;
        anyhow::ensure!(status.success(), "docker network create failed");
        eprintln!("[e2e] Created Docker network: {name}");
        Ok(Self { name })
    }
}

impl Drop for TestNetwork {
    fn drop(&mut self) {
        match Command::new("docker").args(["network", "rm", &self.name]).output() {
            Ok(out) if out.status.success() => {
                eprintln!("[e2e] Removed Docker network: {}", self.name);
            }
            Ok(out) => eprintln!(
                "[e2e] WARNING: failed to remove Docker network {}: {}",
                self.name,
                String::from_utf8_lossy(&out.stderr).trim()
            ),
            Err(e) => eprintln!(
                "[e2e] WARNING: could not run docker to remove network {}: {e}",
                self.name
            ),
        }
    }
}

// ─── Container stack ──────────────────────────────────────────────────────────

/// Fields are dropped in declaration order: the server first, then its dependencies,
/// and finally the network once no container is attached to it anymore.
struct Containers {
    _immich: testcontainers::ContainerAsync<GenericImage>,
    _postgres: testcontainers::ContainerAsync<GenericImage>,
    _valkey: testcontainers::ContainerAsync<GenericImage>,
    _net: TestNetwork,
}

/// Spins up a fully isolated Immich stack on a shared Docker user-defined network.
async fn start_immich_stack() -> Result<(String, Containers)> {
    let net = TestNetwork::create()?;
    let network = net.name.clone();

    let valkey_name = format!("valkey-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    eprintln!("[e2e] Starting Valkey as '{valkey_name}'…");
    let valkey = GenericImage::new("valkey/valkey", "9-alpine")
        .with_wait_for(WaitFor::message_on_stdout("Ready to accept connections"))
        .with_network(&network)
        .with_container_name(&valkey_name)
        .start()
        .await
        .context("start Valkey")?;
    eprintln!("[e2e] Valkey ready");

    let pg_name = format!("postgres-{}", &uuid::Uuid::new_v4().to_string()[..8]);
    eprintln!("[e2e] Starting Postgres as '{pg_name}'…");
    let postgres = GenericImage::new("ghcr.io/immich-app/postgres", "19-vectorchord1.5.0")
        .with_wait_for(WaitFor::message_on_stderr(
            "database system is ready to accept connections",
        ))
        .with_env_var("POSTGRES_PASSWORD", "immich")
        .with_env_var("POSTGRES_USER", "immich")
        .with_env_var("POSTGRES_DB", "immich")
        .with_network(&network)
        .with_container_name(&pg_name)
        .start()
        .await
        .context("start Postgres")?;
    eprintln!("[e2e] Postgres ready");

    let immich_version =
        std::env::var("IMMICH_E2E_VERSION").unwrap_or_else(|_| immich_rs::TARGET_IMMICH_VERSION.to_string());
    eprintln!("[e2e] Starting Immich server {immich_version}…");
    let immich = GenericImage::new("ghcr.io/immich-app/immich-server", &immich_version)
        .with_exposed_port(2283.tcp())
        .with_wait_for(WaitFor::message_on_stdout("Immich Server is listening"))
        .with_network(&network)
        .with_env_var("DB_HOSTNAME", &pg_name)
        .with_env_var("DB_USERNAME", "immich")
        .with_env_var("DB_PASSWORD", "immich")
        .with_env_var("DB_DATABASE_NAME", "immich")
        .with_env_var("REDIS_HOSTNAME", &valkey_name)
        .start()
        .await
        .context("start Immich server")?;

    let host_port = immich.get_host_port_ipv4(2283).await.context("get Immich host port")?;

    let base_url = format!("http://localhost:{host_port}/api/");
    eprintln!("[e2e] Immich reachable at {base_url}");

    Ok((
        base_url,
        Containers {
            _net: net,
            _valkey: valkey,
            _postgres: postgres,
            _immich: immich,
        },
    ))
}

fn test_asset_path(filename: &str) -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("assets")
        .join(filename)
}

/// The name is `été.jpg`, as an RFC 9651 display string.
const UPLOAD_ASSET_DATA: &str = concat!(
    r#"original-file-name=%"%c3%a9t%c3%a9.jpg", "#,
    r#"file-created-at="2024-07-14T09:30:00Z", "#,
    r#"file-modified-at="2024-07-14T09:30:00Z""#,
);

/// An expiring, password-protected link loses both once they are set to `null`.
async fn check_shared_link_can_be_cleared(client: &ImmichClient, asset_id: AssetId) -> Result<()> {
    let link = client
        .shared_links()
        .create_shared_link(
            SharedLinkCreateDTO::new(SharedLinkType::Individual)
                .asset_ids(vec![asset_id])
                .password("pw")
                .expires_at(chrono::Utc::now() + chrono::Duration::days(1)),
        )
        .await
        .context("create protected shared link")?;
    let before = client
        .shared_links()
        .get_shared_link_by_id(link.id)
        .await
        .context("read protected shared link")?;
    assert!(before.password.is_some(), "the link starts with a password");
    assert!(before.expires_at.is_some(), "the link starts with an expiration date");

    client
        .shared_links()
        .update_shared_link(link.id, SharedLinkEditDTO::new().password_null().expires_at_null())
        .await
        .context("clear shared link protection")?;

    let after = client
        .shared_links()
        .get_shared_link_by_id(link.id)
        .await
        .context("read cleared shared link")?;
    assert_eq!((after.password, after.expires_at), (None, None));
    eprintln!("[e2e] ✓ shared link: password and expiration cleared");
    Ok(())
}

async fn rating_of(client: &ImmichClient, asset_id: AssetId) -> Result<Option<i64>> {
    let asset = client
        .assets()
        .get_asset_info(asset_id)
        .await
        .context("read asset rating")?;
    Ok(asset.exif_info.and_then(|exif| exif.rating))
}

async fn is_found_as_unrated(client: &ImmichClient, asset_id: AssetId) -> Result<bool> {
    let unrated = SearchFilter::new().rating(NumberFilterNullable::new().eq_null());
    let found = client
        .search()
        .search_assets(MetadataSearchDTO::new().filter(unrated))
        .await
        .context("search unrated assets")?;
    Ok(found.assets.items.iter().any(|asset| asset.id == asset_id))
}

/// A rejected photo (`-1`) can be read back, and is only found as unrated once its rating is cleared.
async fn check_rating_round_trip(client: &ImmichClient, asset_id: AssetId) -> Result<()> {
    client
        .assets()
        .update_asset(asset_id, UpdateAssetDTO::new().rating(-1))
        .await
        .context("reject asset")?;
    assert_eq!(rating_of(client, asset_id).await?, Some(-1));
    // Without this, a `null` lost on the way would go unnoticed: the search would return every photo.
    assert!(
        !is_found_as_unrated(client, asset_id).await?,
        "a rejected photo is not unrated"
    );

    client
        .assets()
        .update_asset(asset_id, UpdateAssetDTO::new().rating_null())
        .await
        .context("clear asset rating")?;
    tokio::time::timeout(Duration::from_secs(30), async {
        while !is_found_as_unrated(client, asset_id).await? {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        anyhow::Ok(())
    })
    .await
    .context("the photo is found as unrated within 30 seconds")??;
    assert_eq!(rating_of(client, asset_id).await?, None);
    eprintln!("[e2e] ✓ rating: -1 read back, cleared, then found by the unrated search");
    Ok(())
}

async fn check_library_lists_can_be_emptied(client: &ImmichClient) -> Result<()> {
    let owner = client.users().get_my_user().await.context("get library owner")?;
    let library = client
        .libraries()
        .create_library(CreateLibraryDTO::new(owner.id).exclusion_patterns(["**/*.tmp"]))
        .await
        .context("create_library")?;
    assert_eq!(library.exclusion_patterns, ["**/*.tmp"]);

    client
        .libraries()
        .update_library(
            library.id,
            UpdateLibraryDTO::new().exclusion_patterns(Vec::<String>::new()),
        )
        .await
        .context("empty library patterns")?;

    let library = client
        .libraries()
        .get_library(library.id)
        .await
        .context("get_library")?;
    assert_eq!(library.exclusion_patterns, Vec::<String>::new());

    // The server only accepts folders that exist in its container.
    let library = client
        .libraries()
        .update_library(library.id, UpdateLibraryDTO::new().import_paths(["/tmp"]))
        .await
        .context("set library import paths")?;
    assert_eq!(library.import_paths, ["/tmp"]);
    client
        .libraries()
        .update_library(library.id, UpdateLibraryDTO::new().import_paths(Vec::<String>::new()))
        .await
        .context("empty library import paths")?;

    let library = client
        .libraries()
        .get_library(library.id)
        .await
        .context("get_library")?;
    assert_eq!(library.import_paths, Vec::<String>::new());
    eprintln!("[e2e] ✓ library: exclusion patterns and import paths emptied");
    Ok(())
}

async fn check_workflow_steps_can_be_emptied(client: &ImmichClient) -> Result<()> {
    const METHOD: &str = "immich-plugin-core#assetArchive";

    // The server imports its built-in plugin in the background, a few seconds after it starts.
    tokio::time::timeout(Duration::from_secs(60), async {
        while !client
            .plugins()
            .search_plugin_methods()
            .await
            .context("search_plugin_methods")?
            .iter()
            .any(|method| method.key == METHOD)
        {
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
        anyhow::Ok(())
    })
    .await
    .context("the built-in plugin is imported within 60 seconds")??;

    let workflow = client
        .workflows()
        .create_workflow(
            WorkflowCreateDTO::new(WorkflowTrigger::AssetCreate)
                .enabled(false)
                .steps([WorkflowStepDTO::new(METHOD)]),
        )
        .await
        .context("create_workflow")?;
    // Read again: the server's answer to the creation leaves the steps out.
    let before = client
        .workflows()
        .get_workflow(workflow.id)
        .await
        .context("get_workflow")?;
    assert_eq!(before.steps.len(), 1);

    client
        .workflows()
        .update_workflow(
            workflow.id,
            WorkflowUpdateDTO::new().steps(Vec::<WorkflowStepDTO>::new()),
        )
        .await
        .context("empty workflow steps")?;

    let after = client
        .workflows()
        .get_workflow(workflow.id)
        .await
        .context("get_workflow")?;
    assert_eq!(after.steps, []);
    eprintln!("[e2e] ✓ workflow: steps emptied");
    Ok(())
}

/// An API key needs at least one permission: the server says so instead of ignoring the call.
async fn check_api_key_refuses_empty_permissions(client: &ImmichClient) -> Result<()> {
    let key = client
        .api_keys()
        .create_api_key(ApiKeyCreateDTO::new(vec![Permission::AssetRead]).name("empty-permissions"))
        .await
        .context("create API key")?
        .api_key;

    let refused = client
        .api_keys()
        .update_api_key(key.id, ApiKeyUpdateDTO::new().permissions(Vec::<Permission>::new()))
        .await;
    assert!(
        matches!(&refused, Err(immich_rs::Error::Api { details, .. }) if details.status == 400),
        "empty permissions should be refused, got: {refused:?}"
    );

    let key = client.api_keys().get_api_key(key.id).await.context("get_api_key")?;
    assert_eq!(key.permissions, [Permission::AssetRead]);
    eprintln!("[e2e] ✓ API key: empty permissions refused, permissions kept");
    Ok(())
}

/// The list may be empty, since no machine learning container runs: the server accepting the ID is the check.
async fn check_faces_accept_an_asset_id(client: &ImmichClient, asset_id: AssetId) -> Result<()> {
    let faces = client
        .assets()
        .faces()
        .get_faces(asset_id)
        .await
        .context("get_faces with an asset ID")?;
    eprintln!("[e2e] ✓ faces: asset ID accepted, {} face(s)", faces.len());
    Ok(())
}

async fn check_memories_pagination_ends(client: &ImmichClient, asset_id: AssetId) -> Result<()> {
    let memory = client
        .memories()
        .create_memory(
            MemoryCreateDTO::new(MemoryDataDTO::new(2023), chrono::Utc::now(), MemoryType::OnThisDay)
                .asset_ids(vec![asset_id]),
        )
        .await
        .context("create paginated memory")?;

    let memories = tokio::time::timeout(
        Duration::from_secs(30),
        client.memories().search_memories().into_paginator().items().collect(),
    )
    .await
    .context("the memories paginator ends within 30 seconds")?
    .context("paginate memories")?;

    assert_eq!(memories.iter().filter(|m| m.id == memory.id).count(), 1);
    eprintln!("[e2e] ✓ memories: paginator ended with {} item(s)", memories.len());
    Ok(())
}

/// `favorite(false)` leaves the target's flag alone, which the `cleanup_duplicates` example relies on.
async fn check_copy_asset_keeps_target_favorite(
    client: &ImmichClient,
    source_id: AssetId,
    target_id: AssetId,
) -> Result<()> {
    client
        .assets()
        .update_asset(target_id, UpdateAssetDTO::new().is_favorite(true))
        .await
        .context("make target favorite")?;
    client
        .assets()
        .copy_asset(AssetCopyDTO::new(source_id, target_id).favorite(false))
        .await
        .context("copy_asset")?;

    let source = client.assets().get_asset_info(source_id).await.context("read source")?;
    let target = client.assets().get_asset_info(target_id).await.context("read target")?;
    assert_eq!((source.is_favorite, target.is_favorite), (false, true));
    eprintln!("[e2e] ✓ copy_asset: favorite(false) kept the target's favorite");
    Ok(())
}

async fn description_of(client: &ImmichClient, asset_id: AssetId) -> Result<Option<String>> {
    let asset = client
        .assets()
        .get_asset_info(asset_id)
        .await
        .context("read asset description")?;
    Ok(asset.exif_info.and_then(|exif| exif.description))
}

async fn check_description_can_be_cleared(client: &ImmichClient, asset_id: AssetId) -> Result<()> {
    client
        .assets()
        .update_asset(asset_id, UpdateAssetDTO::new().description("Sunset"))
        .await
        .context("set asset description")?;
    assert_eq!(description_of(client, asset_id).await?.as_deref(), Some("Sunset"));

    client
        .assets()
        .update_asset(asset_id, UpdateAssetDTO::new().description_null())
        .await
        .context("clear asset description")?;
    let cleared = description_of(client, asset_id).await?;
    // Immich v4 may still answer with an empty string, and announces `null` for v5.
    assert_eq!(cleared.as_deref().unwrap_or_default(), "");
    eprintln!("[e2e] ✓ description: set, then cleared (read back as {cleared:?})");
    Ok(())
}

/// `asset_ids` are all the assets of the server.
async fn check_metadata_search_pages(client: &ImmichClient, asset_ids: &[AssetId]) -> Result<()> {
    let search = MetadataSearchDTO::new().size(std::num::NonZeroU64::MIN);
    let pages = tokio::time::timeout(
        Duration::from_secs(30),
        client.search().search_assets(search).into_paginator().pages().collect(),
    )
    .await
    .context("the search paginator ends within 30 seconds")?
    .context("paginate search_assets")?;

    assert!(pages.iter().all(|page| page.len() <= 1), "the page size is respected");
    let mut found: Vec<AssetId> = pages.iter().flatten().map(|asset| asset.id).collect();
    let mut expected = asset_ids.to_vec();
    found.sort_unstable();
    expected.sort_unstable();
    assert_eq!(found, expected, "each asset is found once");
    eprintln!("[e2e] ✓ search: {} pages of one asset, none repeated", pages.len());
    Ok(())
}

async fn check_passkeys_answer(client: &ImmichClient) -> Result<()> {
    let passkeys = client
        .authentication()
        .passkeys()
        .search_passkeys()
        .await
        .context("search_passkeys")?;
    eprintln!("[e2e] ✓ passkeys: {} found", passkeys.len());
    Ok(())
}

/// Sends a photo in two parts, with the first one repeated in between as after a lost answer.
async fn check_resumable_upload(client: &ImmichClient) -> Result<()> {
    // SHA-1 of `dummy_6.jpg` in base64.
    const CHECKSUM: &str = "VbHaUB5e8cTN1UZni7DJuENjDsI=";

    let uploads = client.assets().uploads();
    let options = uploads.get_upload_options().await.context("get_upload_options")?;
    let limit = options.limit.context("the server gives its upload limits")?;
    eprintln!("[e2e] Upload limits: {limit}");

    let photo = std::fs::read(test_asset_path("dummy_6.jpg")).context("read test photo")?;
    let (first, _) = photo.split_at(photo.len() / 2);
    let first_len = i64::try_from(first.len())?;

    let started = uploads
        .start_upload(format!("sha=:{CHECKSUM}:"), UPLOAD_ASSET_DATA, first.to_vec())
        .upload_complete("?0")
        .upload_length(i64::try_from(photo.len())?)
        .await
        .context("start_upload")?;
    assert_eq!((started.complete, &started.asset), (Some(false), &None));
    let upload_id = started.upload_id.context("the server gives the upload ID")?;

    let conflict = uploads
        .resume_upload(upload_id, "?0", 0, first.to_vec())
        .await
        .expect_err("a part sent again must be refused");
    assert!(conflict.is_conflict(), "expected a 409, got: {conflict:?}");

    let status = uploads
        .get_upload_status(upload_id)
        .await
        .context("get_upload_status")?;
    assert_eq!((status.offset, status.complete), (Some(first_len), Some(false)));
    let offset = status.offset.context("the server gives the offset")?;

    let done = uploads
        .resume_upload(upload_id, "?1", offset, photo[usize::try_from(offset)?..].to_vec())
        .await
        .context("send the last part")?;
    assert_eq!(done.complete, Some(true));
    let uploaded = done.asset.context("the last part gives the asset")?;
    assert_eq!(uploaded.status, AssetMediaStatus::Created);

    let asset = client
        .assets()
        .get_asset_info(uploaded.id)
        .await
        .context("read the resumed asset")?;
    assert_eq!(
        (asset.checksum.as_str(), asset.original_file_name.as_str()),
        (CHECKSUM, "été.jpg")
    );
    eprintln!("[e2e] ✓ resumable upload: 409 on a repeated part, then completed as été.jpg");
    Ok(())
}

async fn check_cancelled_upload_is_gone(client: &ImmichClient) -> Result<()> {
    let uploads = client.assets().uploads();
    // The server only compares the checksum once the upload is complete.
    let started = uploads
        .start_upload(
            "sha=:AAAAAAAAAAAAAAAAAAAAAAAAAAA=:",
            UPLOAD_ASSET_DATA,
            vec![0xFF, 0xD8],
        )
        .upload_complete("?0")
        .upload_length(1_000)
        .await
        .context("start the upload to cancel")?;
    let upload_id = started.upload_id.context("the server gives the upload ID")?;
    uploads
        .get_upload_status(upload_id)
        .await
        .context("the upload exists before it is cancelled")?;

    uploads.cancel_upload(upload_id).await.context("cancel_upload")?;

    let status = uploads.get_upload_status(upload_id).await;
    assert!(
        matches!(&status, Err(error) if error.is_not_found()),
        "a cancelled upload is not found, got: {status:?}"
    );
    eprintln!("[e2e] ✓ cancelled upload: its status is a 404");
    Ok(())
}

#[cfg(feature = "socketio")]
async fn check_live_events(client: &ImmichClient) -> Result<()> {
    use std::io::Write;

    use immich_rs::ServerEvent;

    let mut events = client.subscribe_events().await.context("subscribe_events")?;

    // Bytes after the end of the image change its SHA-1, so the server has never seen this photo.
    let dir = tempdir()?;
    let photo = dir.path().join("live_event.jpg");
    std::fs::copy(test_asset_path("dummy_6.jpg"), &photo).context("copy test photo")?;
    std::fs::OpenOptions::new()
        .append(true)
        .open(&photo)
        .context("open test photo")?
        .write_all(uuid::Uuid::new_v4().as_bytes())
        .context("make test photo unique")?;

    let started = tokio::time::Instant::now();
    let uploaded = tokio::time::timeout(Duration::from_secs(60), async {
        // The server sends its version once the client has joined its user's room; earlier events would be lost.
        while !matches!(
            events.next_event().await.context("stream ended before the upload")?,
            ServerEvent::ServerVersion(_)
        ) {}
        let uploaded = client
            .upload_asset(UploadOptions::new(&photo))
            .await
            .context("upload live event photo")?;
        let id = serde_json::json!(uploaded.id);
        loop {
            // Photos uploaded earlier may still be reported here.
            if let ServerEvent::UploadSuccess(asset) = events.next_event().await.context("stream ended")?
                && asset["id"] == id
            {
                return anyhow::Ok(uploaded);
            }
        }
    })
    .await
    .context("UploadSuccess arrives within 60 seconds")??;
    eprintln!(
        "[e2e] ✓ live events: UploadSuccess for {} after {:?}",
        uploaded.id,
        started.elapsed()
    );
    events.disconnect().await.context("disconnect live events")?;

    let refused = ImmichClient::builder()
        .base_url(client.base_url().as_str())
        .api_key("refused-key")
        .build()
        .context("build client with a refused key")?;
    let mut events = refused
        .subscribe_events()
        .await
        .context("subscribe with a refused key")?;
    let started = tokio::time::Instant::now();
    tokio::time::timeout(Duration::from_secs(30), async {
        while let Some(event) = events.next_event().await {
            eprintln!("[e2e] Event before the refusal: {event:?}");
        }
    })
    .await
    .context("the stream of a refused key ends within 30 seconds")?;
    eprintln!("[e2e] ✓ live events: refused key ended after {:?}", started.elapsed());
    Ok(())
}

/// Complete E2E "Seeded Demo Instance" validation across all Immich API domains:
/// 1. Seed initial demo instance (Admin + Second User + Single & Bulk Uploads + SHA-1 check)
/// 2. Auth, Users, Sessions & API Keys
/// 3. Assets, Streaming Download & Archives
/// 4. Stacks
/// 5. Albums, Sharing & Activities
/// 6. Tags, Memories, Partners & Shared Links
/// 7. Search, Timeline & People (Paginated Streams)
/// 8. Server, System Config, Queues & Trash
///
/// The `check_*` functions run between steps 7 and 8.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "requires Docker (run with --ignored)"]
#[allow(clippy::too_many_lines)]
async fn full_user_workflow() -> Result<()> {
    if std::env::var("IMMICH_RUN_E2E").is_err() && std::env::var("CI_E2E").is_err() {
        eprintln!("[e2e] Skipped: Set IMMICH_RUN_E2E=1 or CI_E2E=1 to run containerized E2E tests");
        return Ok(());
    }

    let (base_url, _containers) = start_immich_stack().await?;

    let unauth = immich_rs::ImmichClient::builder()
        .base_url(&base_url)
        .max_retries(0)
        .global_timeout(std::time::Duration::from_secs(15))
        .build()
        .context("build unauthenticated client")?;

    // ── Wait for HTTP API ─────────────────────────────────────────────────────
    eprintln!("[e2e] Waiting for HTTP API…");
    let mut ping_ok = false;
    for i in 0..90 {
        match unauth.server().ping_server().await {
            Ok(p) if p.res == "pong" => {
                eprintln!("[e2e] Server ready after ~{}s", i * 2);
                ping_ok = true;
                break;
            }
            Ok(p) => eprintln!("[e2e] Unexpected ping: {:?}", p.res),
            Err(e) if i % 5 == 0 => eprintln!("[e2e] Ping [{i}/90]: {e}"),
            Err(_) => {}
        }
        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
    }
    anyhow::ensure!(ping_ok, "Immich did not respond within 3 minutes");

    // ── 1 & 2. Seed Admin + Second User + Auth + Sessions + API Keys ──────────
    let signup = unauth
        .authentication()
        .sign_up_admin(SignUpDTO::new("admin@e2e.local", "e2e-password-123").name("E2E Admin"))
        .await
        .context("admin signup")?;
    assert!(!signup.id.is_nil());

    let login = unauth
        .authentication()
        .login(LoginCredentialDTO::new("admin@e2e.local", "e2e-password-123"))
        .await
        .context("admin login")?;

    let bearer = immich_rs::ImmichClient::builder()
        .base_url(&base_url)
        .bearer_token(login.access_token)
        .build()
        .context("build bearer client")?;

    let token_valid = bearer
        .authentication()
        .validate_access_token()
        .await
        .context("validate_access_token")?;
    assert!(token_valid.auth_status);

    let auth_status = bearer
        .authentication()
        .get_auth_status()
        .await
        .context("get_auth_status")?;
    assert!(auth_status.password);

    let sessions = bearer.sessions().get_sessions().await.context("get_sessions")?;
    assert!(!sessions.is_empty(), "expected at least 1 active session");

    let api_key = bearer
        .api_keys()
        .create_api_key(ApiKeyCreateDTO::new(vec![Permission::All]).name("e2e-key"))
        .await
        .context("create API key")?;

    let temp_key = bearer
        .api_keys()
        .create_api_key(ApiKeyCreateDTO::new(vec![Permission::AssetRead]).name("temp-key"))
        .await
        .context("create temp API key")?;
    let all_keys = bearer.api_keys().get_api_keys().await.context("get_api_keys")?;
    assert!(all_keys.len() >= 2);
    bearer
        .api_keys()
        .delete_api_key(temp_key.api_key.id)
        .await
        .context("delete temp API key")?;

    let client = immich_rs::ImmichClient::builder()
        .base_url(&base_url)
        .api_key(api_key.secret)
        .build()
        .context("build API-key client")?;

    let me = client.users().get_my_user().await.context("get_my_user")?;
    assert!(me.is_admin);

    // Create second user (for sharing & partner tests)
    let second_user = client
        .users()
        .admin()
        .create_user_admin(
            UserAdminCreateDTO::new("user@e2e.local")
                .name("Second User")
                .password("user-password-123"),
        )
        .await
        .context("create_user_admin")?;
    assert!(!second_user.id.is_nil());

    let admin_users = client
        .users()
        .admin()
        .search_users_admin()
        .await
        .context("search_users_admin")?;
    assert!(admin_users.len() >= 2);

    // Upload profile image
    let dummy_1 = test_asset_path("dummy_1.jpg");
    let profile_res = client
        .upload_profile_image(&dummy_1)
        .await
        .context("upload_profile_image")?;
    assert_eq!(profile_res.user_id, me.id);

    // ── 3. Seed Assets (Single + Bulk + SHA-1 check + Download) ───────────────
    let dummy_1_sha1 = calculate_file_checksum(&dummy_1).await?;
    let asset_1 = client
        .upload_asset(UploadOptions::new(&dummy_1).checksum(&dummy_1_sha1))
        .await
        .context("upload_asset dummy_1")?;
    let asset_1_id = asset_1.id;

    let bulk_paths: Vec<std::path::PathBuf> = (2..=5).map(|i| test_asset_path(&format!("dummy_{i}.jpg"))).collect();
    let bulk_items: Vec<UploadOptions<'_>> = bulk_paths.iter().map(|p| UploadOptions::new(p)).collect();
    let mut bulk_stream = pin!(client.upload_bulk(bulk_items).concurrency(2).into_stream());
    let mut all_asset_ids = vec![asset_1_id];
    while let Some(res) = bulk_stream.next().await {
        let result = res.context("upload_bulk item")?;
        let uploaded = result.uploaded().expect("expected newly uploaded asset");
        all_asset_ids.push(uploaded.id);
    }
    assert_eq!(all_asset_ids.len(), 5);

    // Check bulk upload deduplication via SHA-1
    let bulk_check = client
        .assets()
        .check_bulk_upload(AssetBulkUploadCheckDTO::new(vec![AssetBulkUploadCheckItem::new(
            dummy_1_sha1,
            "dummy_1.jpg",
        )]))
        .await
        .context("check_bulk_upload")?;
    assert_eq!(bulk_check.results.len(), 1);

    // Update asset metadata & favorite
    let updated_asset = client
        .assets()
        .update_asset(
            asset_1_id,
            UpdateAssetDTO::new().is_favorite(true).description("Seeded demo photo"),
        )
        .await
        .context("update_asset")?;
    assert!(updated_asset.is_favorite);

    let asset_stats = client
        .assets()
        .get_asset_statistics()
        .is_favorite(true)
        .await
        .context("get_asset_statistics")?;
    assert!(asset_stats.images >= 1);

    // Download asset and verify binary integrity
    let tmp_dir = tempdir()?;
    let downloaded_path = tmp_dir.path().join("downloaded_dummy_1.jpg");
    client
        .download(asset_1_id, &downloaded_path)
        .await
        .context("download asset")?;
    let downloaded_sha1 = calculate_file_checksum(&downloaded_path).await?;
    assert_eq!(downloaded_sha1, calculate_file_checksum(&dummy_1).await?);

    let download_info = client
        .assets()
        .downloads()
        .get_download_info(DownloadInfoDTO::new().asset_ids(vec![asset_1_id]))
        .await
        .context("get_download_info")?;
    assert!(download_info.total_size > 0);

    // ── 4. Stacks ─────────────────────────────────────────────────────────────
    let stack = client
        .assets()
        .stacks()
        .create_stack(StackCreateDTO::new(vec![all_asset_ids[1], all_asset_ids[2]]))
        .await
        .context("create_stack")?;
    let stacks = client
        .assets()
        .stacks()
        .search_stacks()
        .await
        .context("search_stacks")?;
    assert!(!stacks.is_empty(), "expected created stack in search");
    let fetched_stack = client
        .assets()
        .stacks()
        .get_stack(stack.id)
        .await
        .context("get_stack")?;
    assert_eq!(fetched_stack.id, stack.id);
    client
        .assets()
        .stacks()
        .delete_stack(stack.id)
        .await
        .context("delete_stack")?;

    // ── 5. Albums, Sharing & Activities ───────────────────────────────────────
    let album_name = format!("e2e-demo-{}", uuid::Uuid::new_v4());
    let album = client
        .albums()
        .create_album(CreateAlbumDTO::new(&album_name).description("Seeded demo album"))
        .await
        .context("create_album")?;
    let album_id = album.id;

    client
        .albums()
        .add_assets_to_album(album_id, BulkIdsDTO::new(vec![asset_1_id]))
        .await
        .context("add_assets_to_album")?;

    // Share album with second_user
    client
        .albums()
        .add_users_to_album(
            album_id,
            AddUsersDTO::new(vec![AlbumUserAddDTO::new(second_user.id).role(AlbumUserRole::Editor)]),
        )
        .await
        .context("add_users_to_album")?;

    let shared_albums = client
        .albums()
        .get_all_albums()
        .is_shared(true)
        .await
        .context("get_all_albums shared")?;
    assert!(shared_albums.iter().any(|a| a.id == album_id));

    let album_stats = client
        .albums()
        .get_album_statistics()
        .await
        .context("get_album_statistics")?;
    assert!(album_stats.owned >= 1);

    let activity = client
        .activities()
        .create_activity(ActivityCreateDTO::new(album_id, ReactionType::Comment).comment("Great demo photo!"))
        .await
        .context("create_activity")?;
    let activities = client
        .activities()
        .get_activities(album_id)
        .level(ReactionLevel::Album)
        .await
        .context("get_activities")?;
    assert!(!activities.is_empty(), "expected album activity");
    client
        .activities()
        .delete_activity(activity.id)
        .await
        .context("delete_activity")?;

    // ── 6. Tags, Memories, Partners & Shared Links ────────────────────────────
    let tag = client
        .tags()
        .create_tag(TagCreateDTO::new("e2e-vacation"))
        .await
        .context("create_tag")?;
    client
        .tags()
        .tag_assets(tag.id, BulkIdsDTO::new(vec![asset_1_id]))
        .await
        .context("tag_assets")?;
    let all_tags = client.tags().get_all_tags().await.context("get_all_tags")?;
    assert!(all_tags.iter().any(|t| t.id == tag.id));

    let now = chrono::Utc::now();
    let memory = client
        .memories()
        .create_memory(
            MemoryCreateDTO::new(MemoryDataDTO::new(2024), now, MemoryType::OnThisDay).asset_ids(vec![asset_1_id]),
        )
        .await
        .context("create_memory")?;
    let memories = client.memories().search_memories().await.context("search_memories")?;
    assert!(memories.iter().any(|m| m.id == memory.id));
    client
        .memories()
        .delete_memory(memory.id)
        .await
        .context("delete_memory")?;

    let partner = client
        .partners()
        .create_partner(PartnerCreateDTO::new(second_user.id))
        .await
        .context("create_partner")?;
    assert_eq!(partner.id, second_user.id);
    client
        .partners()
        .remove_partner(second_user.id)
        .await
        .context("remove_partner")?;

    let shared_link = client
        .shared_links()
        .create_shared_link(
            SharedLinkCreateDTO::new(SharedLinkType::Album)
                .album_id(album_id)
                .description("Public demo share"),
        )
        .await
        .context("create_shared_link")?;
    let links = client
        .shared_links()
        .get_all_shared_links()
        .await
        .context("get_all_shared_links")?;
    assert!(links.iter().any(|l| l.id == shared_link.id));
    client
        .shared_links()
        .remove_shared_link(shared_link.id)
        .await
        .context("remove_shared_link")?;

    // ── 7. Search, Timeline & People (Paginated Stream) ───────────────────────
    let search_res = client
        .search()
        .search_assets(MetadataSearchDTO::new().is_favorite(true))
        .await
        .context("search_assets")?;
    assert!(!search_res.assets.items.is_empty(), "expected favorite asset in search");

    let album_assets = client
        .search()
        .search_assets(MetadataSearchDTO::new().album_ids(vec![album_id]))
        .await
        .context("search_assets in album")?;
    assert!(!album_assets.assets.items.is_empty(), "expected assets in album");

    let random_assets = client
        .search()
        .search_random(RandomSearchDTO::new().size(std::num::NonZeroU64::new(2).unwrap()))
        .await
        .context("search_random")?;
    assert!(!random_assets.is_empty(), "expected random assets");

    let _buckets = client.timeline().get_time_buckets().await.context("get_time_buckets")?;

    let created_person = client
        .people()
        .create_person(PersonCreateDTO::new().name("Demo Person"))
        .await
        .context("create_person")?;
    let person_info = client
        .people()
        .get_person(created_person.id)
        .await
        .context("get_person")?;
    assert_eq!(person_info.name.as_deref(), Some("Demo Person"));

    let mut people_stream = pin!(
        client
            .people()
            .get_all_people()
            .with_hidden(true)
            .into_paginator()
            .pages()
    );
    while let Some(page) = people_stream.next().await {
        let _ = page.context("get_all_people page")?;
    }

    check_shared_link_can_be_cleared(&client, asset_1_id).await?;
    check_rating_round_trip(&client, all_asset_ids[3]).await?;
    check_library_lists_can_be_emptied(&client).await?;
    check_workflow_steps_can_be_emptied(&client).await?;
    check_api_key_refuses_empty_permissions(&client).await?;
    check_faces_accept_an_asset_id(&client, asset_1_id).await?;
    check_memories_pagination_ends(&client, asset_1_id).await?;
    check_copy_asset_keeps_target_favorite(&client, all_asset_ids[3], all_asset_ids[4]).await?;
    check_description_can_be_cleared(&client, asset_1_id).await?;
    check_passkeys_answer(&client).await?;
    // Before the checks that upload other assets.
    check_metadata_search_pages(&client, &all_asset_ids).await?;
    check_resumable_upload(&client).await?;
    check_cancelled_upload_is_gone(&client).await?;
    #[cfg(feature = "socketio")]
    check_live_events(&client).await?;
    #[cfg(not(feature = "socketio"))]
    eprintln!("[e2e] Skipped the live events check: add `--features socketio` to run it");

    // ── 8. Server, System Config, Queues & Trash Cleanup ─────────────────────
    let about = client.server().get_about_info().await.context("get_about_info")?;
    assert!(!about.version.is_empty(), "expected non-empty version");
    let version = client
        .server()
        .get_server_version()
        .await
        .context("get_server_version")?;
    assert!(version.major >= 1);
    let _storage = client.server().get_storage().await.context("get_storage")?;
    let _server_stats = client
        .server()
        .get_server_statistics()
        .await
        .context("get_server_statistics")?;
    let _sys_config = client.system().config().get_config().await.context("get_config")?;
    let queues = client.queues().get_queues().await.context("get_queues")?;
    assert!(!queues.is_empty(), "expected background job queues");

    // Delete all seeded assets + empty trash + delete album
    client
        .assets()
        .delete_assets(AssetBulkDeleteDTO::new(all_asset_ids).force(true))
        .await
        .context("delete_assets")?;
    client.trash().empty_trash().await.context("empty_trash")?;

    client.albums().delete_album(album_id).await.context("delete_album")?;

    let album_gone = client.albums().get_album_info(album_id).await;
    assert!(
        matches!(album_gone, Err(immich_rs::Error::Album(_))),
        "deleted album should return Album error, got: {album_gone:?}"
    );

    eprintln!("[e2e] ✓ full_user_workflow (Seeded Demo Instance) passed");
    Ok(())
}
