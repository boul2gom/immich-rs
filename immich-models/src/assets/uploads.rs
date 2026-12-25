// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! `OpenAPI` data models for `uploads`.

pub use crate::assets::AssetVisibility;
pub use crate::id::AssetId;

/// `UploadAssetData`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `file_created_at` | [`DateTime<Utc>`](::chrono::DateTime) | ✓ | File creation date (pattern: `^(?:(?:\d\d[2468][048]\|\d\d[13579][26]\|\d\d0[48]\|[02468][048]00\|[13579][26]00)-02-29\|\d{4}-(?:(?:0[13578]\|1[02])-(?:0[1-9]\|[12]\d\|3[01])\|(?:0[469]\|11)-(?:0[1-9]\|[12]\d\|30)\|(?:02)-(?:0[1-9]\|1\d\|2[0-8])))T(?:(?:[01]\d\|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z\|([+-](?:[01]\d\|2[0-3]):[0-5]\d)))$`) |
/// | `file_modified_at` | [`DateTime<Utc>`](::chrono::DateTime) | ✓ | File modification date (pattern: `^(?:(?:\d\d[2468][048]\|\d\d[13579][26]\|\d\d0[48]\|[02468][048]00\|[13579][26]00)-02-29\|\d{4}-(?:(?:0[13578]\|1[02])-(?:0[1-9]\|[12]\d\|3[01])\|(?:0[469]\|11)-(?:0[1-9]\|[12]\d\|30)\|(?:02)-(?:0[1-9]\|1\d\|2[0-8])))T(?:(?:[01]\d\|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z\|([+-](?:[01]\d\|2[0-3]):[0-5]\d)))$`) |
/// | `i_cloud_id` | [`String`](::std::string::String) |  | iCloud identifier for assets from `iOS` devices |
/// | `is_favorite` | `bool` |  | Favorite status |
/// | `live_photo_video_id` | [`AssetId`] |  | Live photo ID for assets from `iOS` devices (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`) |
/// | `original_file_name` | [`String`](::std::string::String) | ✓ | Original filename; non-ASCII names must be sent as a display string |
/// | `visibility` | [`AssetVisibility`] |  |  |
///
/// See: <https://api.immich.app/models/UploadAssetData>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct UploadAssetData {
    /// File creation date (pattern: `^(?:(?:\d\d[2468][048]|\d\d[13579][26]|\d\d0[48]|[02468][048]00|[13579][26]00)-02-29|\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\d|30)|(?:02)-(?:0[1-9]|1\d|2[0-8])))T(?:(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|([+-](?:[01]\d|2[0-3]):[0-5]\d)))$`) (required)
    #[serde(rename = "file-created-at")]
    pub file_created_at: ::chrono::DateTime<::chrono::offset::Utc>,
    /// File modification date (pattern: `^(?:(?:\d\d[2468][048]|\d\d[13579][26]|\d\d0[48]|[02468][048]00|[13579][26]00)-02-29|\d{4}-(?:(?:0[13578]|1[02])-(?:0[1-9]|[12]\d|3[01])|(?:0[469]|11)-(?:0[1-9]|[12]\d|30)|(?:02)-(?:0[1-9]|1\d|2[0-8])))T(?:(?:[01]\d|2[0-3]):[0-5]\d:[0-5]\d(?:\.\d+)?(?:Z|([+-](?:[01]\d|2[0-3]):[0-5]\d)))$`) (required)
    #[serde(rename = "file-modified-at")]
    pub file_modified_at: ::chrono::DateTime<::chrono::offset::Utc>,
    /// iCloud identifier for assets from `iOS` devices
    #[serde(
        rename = "i-cloud-id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub i_cloud_id: Option<String>,
    /// Favorite status
    #[serde(
        rename = "is-favorite",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_favorite: Option<bool>,
    /// Live photo ID for assets from `iOS` devices (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`)
    #[serde(
        rename = "live-photo-video-id",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub live_photo_video_id: Option<AssetId>,
    /// Original filename; non-ASCII names must be sent as a display string (required)
    #[serde(rename = "original-file-name")]
    pub original_file_name: String,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub visibility: Option<AssetVisibility>,
}

impl UploadAssetData {
    /// Creates a new [`UploadAssetData`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(
        file_created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        file_modified_at: ::chrono::DateTime<::chrono::offset::Utc>,
        original_file_name: impl Into<String>,
    ) -> Self {
        Self {
            file_created_at,
            file_modified_at,
            i_cloud_id: None,
            is_favorite: None,
            live_photo_video_id: None,
            original_file_name: original_file_name.into(),
            visibility: None,
        }
    }
    /// Sets `file_created_at`.
    #[must_use]
    pub fn file_created_at(mut self, value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
        self.file_created_at = value;
        self
    }
    /// Sets `file_modified_at`.
    #[must_use]
    pub fn file_modified_at(mut self, value: ::chrono::DateTime<::chrono::offset::Utc>) -> Self {
        self.file_modified_at = value;
        self
    }
    /// Sets `i_cloud_id`.
    #[must_use]
    pub fn i_cloud_id(mut self, value: impl Into<String>) -> Self {
        self.i_cloud_id = Some(value.into());
        self
    }
    /// Sets or clears `i_cloud_id`.
    #[must_use]
    pub fn set_i_cloud_id(mut self, value: Option<String>) -> Self {
        self.i_cloud_id = value;
        self
    }
    /// Sets `is_favorite`.
    #[must_use]
    pub fn is_favorite(mut self, value: bool) -> Self {
        self.is_favorite = Some(value);
        self
    }
    /// Sets or clears `is_favorite`.
    #[must_use]
    pub fn set_is_favorite(mut self, value: Option<bool>) -> Self {
        self.is_favorite = value;
        self
    }
    /// Sets `live_photo_video_id`.
    #[must_use]
    pub fn live_photo_video_id(mut self, value: impl Into<AssetId>) -> Self {
        self.live_photo_video_id = Some(value.into());
        self
    }
    /// Sets or clears `live_photo_video_id`.
    #[must_use]
    pub fn set_live_photo_video_id(mut self, value: Option<AssetId>) -> Self {
        self.live_photo_video_id = value;
        self
    }
    /// Sets `original_file_name`.
    #[must_use]
    pub fn original_file_name(mut self, value: impl Into<String>) -> Self {
        self.original_file_name = value.into();
        self
    }
    /// Sets `visibility`.
    #[must_use]
    pub fn visibility(mut self, value: AssetVisibility) -> Self {
        self.visibility = Some(value);
        self
    }
    /// Sets or clears `visibility`.
    #[must_use]
    pub fn set_visibility(mut self, value: Option<AssetVisibility>) -> Self {
        self.visibility = value;
        self
    }
}
