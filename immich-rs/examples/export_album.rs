//! Export all assets from an Immich album to a local directory with live transfer progress.
//!
//! # Usage
//! ```sh
//! export IMMICH_INSTANCE_URL="https://photos.example.com/api"
//! export IMMICH_API_KEY="your-api-key"
//! cargo run -p immich-rs --example export_album
//! ```

#![allow(clippy::print_stdout)]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result};
use futures_util::StreamExt;
use immich_rs::ImmichClient;
use immich_rs::models::id::AlbumId;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let client = ImmichClient::from_env()
        .context("Failed to initialize ImmichClient from IMMICH_INSTANCE_URL and IMMICH_API_KEY")?;

    println!(
        "🔍 Searching for albums on {}",
        client.base_url().host_str().unwrap_or("unknown host")
    );
    let albums = client
        .albums()
        .get_all_albums()
        .await
        .context("Failed to retrieve albums")?;

    if albums.is_empty() {
        println!("⚠️ No albums found on the server.");
        return Ok(());
    }

    let target_album = &albums[0];
    println!(
        "📁 Selected album: '{}' (id: {}, asset count: {})",
        target_album.album_name, target_album.id, target_album.asset_count
    );

    let assets: Vec<_> = client
        .search()
        .search_assets(immich_models::search::MetadataSearchDTO::new().album_ids(vec![target_album.id]))
        .into_paginator()
        .items()
        .try_collect()
        .await
        .context("Failed to fetch album assets")?;

    if assets.is_empty() {
        println!("⚠️ Album contains no downloadable assets.");
        return Ok(());
    }

    let out_dir = PathBuf::from("exported_albums").join(safe_dir_name(&target_album.album_name, target_album.id));
    tokio::fs::create_dir_all(&out_dir)
        .await
        .with_context(|| format!("Failed to create destination folder: {}", out_dir.display()))?;

    println!(
        "⬇️ Exporting {} assets to '{}' (concurrency: 3)...",
        assets.len(),
        out_dir.display()
    );

    let total = assets.len();
    let completed = Arc::new(AtomicUsize::new(0));

    let download_stream = futures_util::stream::iter(assets).map(|asset| {
        let client = client.clone();
        let out_dir = out_dir.clone();
        let completed = Arc::clone(&completed);

        async move {
            let file_name = format!("{}.bin", asset.id);
            let dest_path = out_dir.join(&file_name);

            let progress_sender = immich_rs::ProgressSender::Callback(Arc::new({
                let file_name = file_name.clone();
                move |progress| {
                    if let Some(pct) = progress.percentage() {
                        tracing::debug!(file = %file_name, percent = pct, "Download in progress");
                    }
                }
            }));

            client
                .download_with_progress(asset.id, &dest_path, progress_sender)
                .await
                .with_context(|| format!("Failed to download asset {}", asset.id))?;

            let count = completed.fetch_add(1, Ordering::Relaxed) + 1;
            println!("  ✓ [{count}/{total}] Downloaded {file_name}");

            Ok::<(), anyhow::Error>(())
        }
    });

    let results: Vec<Result<()>> = download_stream.buffer_unordered(3).collect().await;
    let mut success_count = 0;
    for res in results {
        match res {
            Ok(()) => success_count += 1,
            Err(e) => tracing::error!("Failed to export file: {e:#}"),
        }
    }

    println!(
        "🎉 Export finished! Successfully downloaded {success_count}/{total} assets into '{}'.",
        out_dir.display()
    );
    Ok(())
}

/// Turns an album name into one folder name that cannot lead outside the export folder.
fn safe_dir_name(album_name: &str, album_id: AlbumId) -> String {
    // Windows drops trailing dots and spaces, so ".. " would still mean the parent folder.
    if album_name.chars().all(|c| c == '.' || c.is_whitespace()) {
        return album_id.to_string();
    }
    // `:` starts a drive path on Windows, such as `C:folder`.
    album_name.replace(['/', '\\', ':'], "_")
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;

    use super::*;

    #[test]
    fn safe_dir_name_stays_inside_the_export_folder() {
        let id = AlbumId::from(Uuid::from_u128(7));
        let id_name = id.to_string();

        for (album_name, expected) in [
            ("Vacances", "Vacances"),
            ("St. John's ...", "St. John's ..."),
            ("a/b", "a_b"),
            ("a\\b", "a_b"),
            ("../../etc", ".._.._etc"),
            ("/etc", "_etc"),
            ("C:evil", "C_evil"),
            ("..", &id_name),
            (".", &id_name),
            ("", &id_name),
            ("   ", &id_name),
            (".. .", &id_name),
        ] {
            assert_eq!(safe_dir_name(album_name, id), expected, "{album_name:?}");
        }
    }
}
