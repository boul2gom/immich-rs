//! Helper for bulk uploading assets with bounded concurrency and upstream SHA-1 deduplication.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::path::PathBuf;

use futures_util::stream::{self, StreamExt};
use immich_models::assets::{
    AssetBulkUploadCheckDTO, AssetBulkUploadCheckItem, AssetMediaResponseDTO, AssetMediaStatus, AssetRejectReason,
    AssetUploadAction,
};
use immich_models::id::AssetId;

use crate::client::ImmichClient;
use crate::error::Result;
use crate::upload::UploadOptions;

/// Item to be uploaded in bulk (type alias for [`UploadOptions`]).
pub type BulkUploadItem<'a> = UploadOptions<'a>;

/// Result of an individual asset processing step within a bulk upload operation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BulkUploadResult {
    /// Asset was uploaded successfully to Immich.
    Uploaded(AssetMediaResponseDTO),
    /// Asset already exists on Immich, according to the server's bulk check or to its answer to the upload.
    Duplicate {
        /// Local path of the asset.
        path: PathBuf,
        /// Existing asset ID on the Immich server, if returned by the check.
        existing_asset_id: Option<AssetId>,
    },
    /// Asset was rejected by Immich's bulk check for a non-duplicate reason (e.g. unsupported format).
    Rejected {
        /// Local path of the asset that was rejected.
        path: PathBuf,
        /// Server-reported rejection reason, if any.
        reason: Option<AssetRejectReason>,
    },
}

impl BulkUploadResult {
    /// Returns `true` if the asset was newly uploaded.
    #[must_use]
    pub const fn is_uploaded(&self) -> bool {
        matches!(self, Self::Uploaded(_))
    }

    /// Returns `true` if the asset already exists on Immich.
    #[must_use]
    pub const fn is_duplicate(&self) -> bool {
        matches!(self, Self::Duplicate { .. })
    }

    /// Returns `true` if the asset was rejected for a non-duplicate reason.
    #[must_use]
    pub const fn is_rejected(&self) -> bool {
        matches!(self, Self::Rejected { .. })
    }

    /// Returns the uploaded asset DTO if newly uploaded, or `None` if skipped or rejected.
    #[must_use]
    pub fn uploaded(self) -> Option<AssetMediaResponseDTO> {
        match self {
            Self::Uploaded(dto) => Some(dto),
            Self::Duplicate { .. } | Self::Rejected { .. } => None,
        }
    }
}

/// Fluent builder for orchestrating bulk asset uploads with concurrency control and upstream deduplication.
#[derive(Debug)]
#[must_use = "bulk upload operations are lazy and do nothing unless .into_stream() is called"]
pub struct BulkUploadBuilder<'a, I> {
    client: ImmichClient,
    assets: I,
    concurrency: usize,
    check_duplicates: bool,
    _marker: std::marker::PhantomData<&'a ()>,
}

impl<'a, I> BulkUploadBuilder<'a, I>
where
    I: IntoIterator<Item = UploadOptions<'a>> + Send + 'a,
    I::IntoIter: Send,
{
    pub(crate) const fn new(client: ImmichClient, assets: I) -> Self {
        Self {
            client,
            assets,
            concurrency: 4,
            check_duplicates: true,
            _marker: std::marker::PhantomData,
        }
    }

    /// Sets the maximum number of simultaneous checksum and upload workers (defaults to `4`).
    ///
    /// Clamped to at least `1`.
    pub fn concurrency(mut self, concurrency: usize) -> Self {
        self.concurrency = concurrency.max(1);
        self
    }

    /// Enables or disables pre-upload duplicate and format checks via Immich's `checkBulkUpload` API (defaults to `true`).
    pub const fn check_duplicates(mut self, check: bool) -> Self {
        self.check_duplicates = check;
        self
    }

    /// Converts this builder into an asynchronous [`Stream`](futures_core::Stream) yielding [`BulkUploadResult`] items.
    ///
    /// Files are read and checked in batches, so the first uploads start before the last files are read. A file that
    /// cannot be read or uploaded yields an error, and the others continue. A check that fails ends the stream after
    /// its error and the uploads already started.
    pub fn into_stream(self) -> impl futures_core::Stream<Item = Result<BulkUploadResult>> + Send + 'a {
        let Self {
            client,
            assets,
            concurrency,
            check_duplicates,
            ..
        } = self;
        let steps = if check_duplicates {
            check_in_batches(client.clone(), assets, concurrency).left_stream()
        } else {
            stream::iter(assets).map(Step::Upload).right_stream()
        };
        steps
            .map(move |step| run_step(client.clone(), step))
            .buffer_unordered(concurrency)
    }
}

/// Files of one duplicate check. Immich refuses a request over 10 MB, and nothing is uploaded before the first check.
const CHECK_BATCH: usize = 100;

/// What remains to do for a file.
enum Step<'a> {
    Upload(UploadOptions<'a>),
    Done(Result<BulkUploadResult>),
}

async fn run_step(client: ImmichClient, step: Step<'_>) -> Result<BulkUploadResult> {
    let item = match step {
        Step::Upload(item) => item,
        Step::Done(result) => return result,
    };
    let path = item.path;
    let asset = client.upload_asset(item).await?;
    if asset.status == AssetMediaStatus::Duplicate {
        return Ok(BulkUploadResult::Duplicate {
            path: path.to_path_buf(),
            existing_asset_id: Some(asset.id),
        });
    }
    Ok(BulkUploadResult::Uploaded(asset))
}

/// Computes the missing checksums, then asks the server which files to upload, one batch after the other.
fn check_in_batches<'a, I>(
    client: ImmichClient,
    assets: I,
    concurrency: usize,
) -> impl futures_core::Stream<Item = Step<'a>> + Send + 'a
where
    I: IntoIterator<Item = UploadOptions<'a>> + Send + 'a,
    I::IntoIter: Send,
{
    // `buffered` keeps the order of the list, so the same files always make the same batches.
    let hashed = stream::iter(assets).map(with_checksum).buffered(concurrency);
    let mut batches = Box::pin(hashed.chunks(CHECK_BATCH));

    async_stream::stream! {
        while let Some(batch) = batches.next().await {
            let mut items = Vec::with_capacity(batch.len());
            for hashed in batch {
                match hashed {
                    Ok(item) => items.push(item),
                    Err(error) => yield Step::Done(Err(error)),
                }
            }
            if items.is_empty() {
                continue;
            }

            let checks = items.iter().enumerate().map(|(index, item)| {
                AssetBulkUploadCheckItem::new(item.checksum.as_deref().unwrap_or_default(), index.to_string())
            });
            let checks = AssetBulkUploadCheckDTO::new(checks);
            let mut results: BTreeMap<String, _> = match client.assets().check_bulk_upload(checks).await {
                Ok(response) => response.results.into_iter().map(|result| (result.id.clone(), result)).collect(),
                Err(error) => {
                    yield Step::Done(Err(error));
                    return;
                }
            };

            for (index, item) in items.into_iter().enumerate() {
                yield match results.remove(&index.to_string()) {
                    Some(result) if result.action == AssetUploadAction::Reject => {
                        let path = item.path.to_path_buf();
                        Step::Done(Ok(if result.reason == Some(AssetRejectReason::Duplicate) {
                            BulkUploadResult::Duplicate { path, existing_asset_id: result.asset_id }
                        } else {
                            BulkUploadResult::Rejected { path, reason: result.reason }
                        }))
                    }
                    _ => Step::Upload(item),
                };
            }
        }
    }
}

async fn with_checksum(mut item: UploadOptions<'_>) -> Result<UploadOptions<'_>> {
    if item.checksum.is_none() {
        item.checksum = Some(Cow::Owned(
            crate::utils::checksum::calculate_file_checksum(item.path).await?,
        ));
    }
    Ok(item)
}

impl ImmichClient {
    /// Initiates a bulk upload operation with configurable concurrency and upstream deduplication checks.
    ///
    /// By default:
    /// - Upstream duplicate and rejection checking is **enabled** via Immich's `POST /assets/bulk-upload-check` API.
    /// - Concurrency is set to `4` simultaneous workers for both SHA-1 hashing and HTTP uploads.
    #[must_use = "bulk upload operations are lazy and do nothing unless .into_stream() is called"]
    pub fn upload_bulk<'a, I>(&self, assets: I) -> BulkUploadBuilder<'a, I>
    where
        I: IntoIterator<Item = UploadOptions<'a>> + Send + 'a,
        I::IntoIter: Send,
    {
        BulkUploadBuilder::new(self.clone(), assets)
    }
}
