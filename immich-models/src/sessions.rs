// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! `OpenAPI` data models for `sessions`.

pub use crate::id::SessionId;

/// `SessionCreateDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `device_os` | [`String`](::std::string::String) |  | Device OS |
/// | `device_type` | [`String`](::std::string::String) |  | Device type |
/// | `duration` | `NonZeroU64` |  | Session duration in seconds |
///
/// See: <https://api.immich.app/models/SessionCreateDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct SessionCreateDTO {
    /// Device OS
    #[serde(
        rename = "deviceOS",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub device_os: Option<Option<String>>,
    /// Device type
    #[serde(
        rename = "deviceType",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub device_type: Option<Option<String>>,
    /// Session duration in seconds
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub duration: Option<::std::num::NonZeroU64>,
}

impl SessionCreateDTO {
    /// Creates a new [`SessionCreateDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new() -> Self {
        Self {
            device_os: None,
            device_type: None,
            duration: None,
        }
    }
    /// Sets `device_os`.
    #[must_use]
    pub fn device_os(mut self, value: impl Into<String>) -> Self {
        self.device_os = Some(Some(value.into()));
        self
    }
    /// Sets `device_os`, or leaves it out of the request when `None`. Use [`device_os_null`](Self::device_os_null) to send `null`.
    #[must_use]
    pub fn set_device_os(mut self, value: Option<String>) -> Self {
        self.device_os = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `device_os`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn device_os_null(mut self) -> Self {
        self.device_os = Some(None);
        self
    }
    /// Sets `device_type`.
    #[must_use]
    pub fn device_type(mut self, value: impl Into<String>) -> Self {
        self.device_type = Some(Some(value.into()));
        self
    }
    /// Sets `device_type`, or leaves it out of the request when `None`. Use [`device_type_null`](Self::device_type_null) to send `null`.
    #[must_use]
    pub fn set_device_type(mut self, value: Option<String>) -> Self {
        self.device_type = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `device_type`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn device_type_null(mut self) -> Self {
        self.device_type = Some(None);
        self
    }
    /// Sets `duration`.
    #[must_use]
    pub fn duration(mut self, value: ::std::num::NonZeroU64) -> Self {
        self.duration = Some(value);
        self
    }
    /// Sets or clears `duration`.
    #[must_use]
    pub fn set_duration(mut self, value: Option<::std::num::NonZeroU64>) -> Self {
        self.duration = value;
        self
    }
}

/// `SessionCreateResponseDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `app_version` | [`String`](::std::string::String) | ✓ | App version |
/// | `created_at` | [`String`](::std::string::String) | ✓ | Creation date |
/// | `current` | `bool` | ✓ | Is current session |
/// | `device_os` | [`String`](::std::string::String) | ✓ | Device OS |
/// | `device_type` | [`String`](::std::string::String) | ✓ | Device type |
/// | `expires_at` | [`String`](::std::string::String) |  | Expiration date |
/// | `id` | [`SessionId`] | ✓ | Session ID (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`) |
/// | `is_pending_sync_reset` | `bool` | ✓ | Is pending sync reset |
/// | `token` | [`String`](::std::string::String) | ✓ | Session token |
/// | `updated_at` | [`String`](::std::string::String) | ✓ | Last update date |
///
/// See: <https://api.immich.app/models/SessionCreateResponseDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct SessionCreateResponseDTO {
    /// App version (required)
    #[serde(rename = "appVersion")]
    pub app_version: Option<String>,
    /// Creation date (required)
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Is current session (required)
    pub current: bool,
    /// Device OS (required)
    #[serde(rename = "deviceOS")]
    pub device_os: Option<String>,
    /// Device type (required)
    #[serde(rename = "deviceType")]
    pub device_type: Option<String>,
    /// Expiration date
    #[serde(
        rename = "expiresAt",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub expires_at: Option<String>,
    /// Session ID (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`) (required)
    pub id: SessionId,
    /// Is pending sync reset (required)
    #[serde(rename = "isPendingSyncReset")]
    pub is_pending_sync_reset: bool,
    /// Session token (required)
    pub token: String,
    /// Last update date (required)
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

impl ::std::fmt::Debug for SessionCreateResponseDTO {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("SessionCreateResponseDTO")
            .field("app_version", &self.app_version)
            .field("created_at", &self.created_at)
            .field("current", &self.current)
            .field("device_os", &self.device_os)
            .field("device_type", &self.device_type)
            .field("expires_at", &self.expires_at)
            .field("id", &self.id)
            .field("is_pending_sync_reset", &self.is_pending_sync_reset)
            .field("token", &"[REDACTED]")
            .field("updated_at", &self.updated_at)
            .finish()
    }
}

impl SessionCreateResponseDTO {
    /// Creates a new [`SessionCreateResponseDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(
        created_at: impl Into<String>,
        current: bool,
        id: impl Into<SessionId>,
        is_pending_sync_reset: bool,
        token: impl Into<String>,
        updated_at: impl Into<String>,
    ) -> Self {
        Self {
            app_version: None,
            created_at: created_at.into(),
            current,
            device_os: None,
            device_type: None,
            expires_at: None,
            id: id.into(),
            is_pending_sync_reset,
            token: token.into(),
            updated_at: updated_at.into(),
        }
    }
    /// Sets `app_version`.
    #[must_use]
    pub fn app_version(mut self, value: impl Into<String>) -> Self {
        self.app_version = Some(value.into());
        self
    }
    /// Sets or clears `app_version`.
    #[must_use]
    pub fn set_app_version(mut self, value: Option<String>) -> Self {
        self.app_version = value;
        self
    }
    /// Sets `created_at`.
    #[must_use]
    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = value.into();
        self
    }
    /// Sets `current`.
    #[must_use]
    pub fn current(mut self, value: bool) -> Self {
        self.current = value;
        self
    }
    /// Sets `device_os`.
    #[must_use]
    pub fn device_os(mut self, value: impl Into<String>) -> Self {
        self.device_os = Some(value.into());
        self
    }
    /// Sets or clears `device_os`.
    #[must_use]
    pub fn set_device_os(mut self, value: Option<String>) -> Self {
        self.device_os = value;
        self
    }
    /// Sets `device_type`.
    #[must_use]
    pub fn device_type(mut self, value: impl Into<String>) -> Self {
        self.device_type = Some(value.into());
        self
    }
    /// Sets or clears `device_type`.
    #[must_use]
    pub fn set_device_type(mut self, value: Option<String>) -> Self {
        self.device_type = value;
        self
    }
    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }
    /// Sets or clears `expires_at`.
    #[must_use]
    pub fn set_expires_at(mut self, value: Option<String>) -> Self {
        self.expires_at = value;
        self
    }
    /// Sets `id`.
    #[must_use]
    pub fn id(mut self, value: impl Into<SessionId>) -> Self {
        self.id = value.into();
        self
    }
    /// Sets `is_pending_sync_reset`.
    #[must_use]
    pub fn is_pending_sync_reset(mut self, value: bool) -> Self {
        self.is_pending_sync_reset = value;
        self
    }
    /// Sets `token`.
    #[must_use]
    pub fn token(mut self, value: impl Into<String>) -> Self {
        self.token = value.into();
        self
    }
    /// Sets `updated_at`.
    #[must_use]
    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = value.into();
        self
    }
}

/// `SessionResponseDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `app_version` | [`String`](::std::string::String) | ✓ | App version |
/// | `created_at` | [`String`](::std::string::String) | ✓ | Creation date |
/// | `current` | `bool` | ✓ | Is current session |
/// | `device_os` | [`String`](::std::string::String) | ✓ | Device OS |
/// | `device_type` | [`String`](::std::string::String) | ✓ | Device type |
/// | `expires_at` | [`String`](::std::string::String) |  | Expiration date |
/// | `id` | [`SessionId`] | ✓ | Session ID (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`) |
/// | `is_pending_sync_reset` | `bool` | ✓ | Is pending sync reset |
/// | `updated_at` | [`String`](::std::string::String) | ✓ | Last update date |
///
/// See: <https://api.immich.app/models/SessionResponseDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct SessionResponseDTO {
    /// App version (required)
    #[serde(rename = "appVersion")]
    pub app_version: Option<String>,
    /// Creation date (required)
    #[serde(rename = "createdAt")]
    pub created_at: String,
    /// Is current session (required)
    pub current: bool,
    /// Device OS (required)
    #[serde(rename = "deviceOS")]
    pub device_os: Option<String>,
    /// Device type (required)
    #[serde(rename = "deviceType")]
    pub device_type: Option<String>,
    /// Expiration date
    #[serde(
        rename = "expiresAt",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub expires_at: Option<String>,
    /// Session ID (pattern: `^([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-4[0-9a-fA-F]{3}-[89abAB][0-9a-fA-F]{3}-[0-9a-fA-F]{12})$`) (required)
    pub id: SessionId,
    /// Is pending sync reset (required)
    #[serde(rename = "isPendingSyncReset")]
    pub is_pending_sync_reset: bool,
    /// Last update date (required)
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

impl SessionResponseDTO {
    /// Creates a new [`SessionResponseDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(
        created_at: impl Into<String>,
        current: bool,
        id: impl Into<SessionId>,
        is_pending_sync_reset: bool,
        updated_at: impl Into<String>,
    ) -> Self {
        Self {
            app_version: None,
            created_at: created_at.into(),
            current,
            device_os: None,
            device_type: None,
            expires_at: None,
            id: id.into(),
            is_pending_sync_reset,
            updated_at: updated_at.into(),
        }
    }
    /// Sets `app_version`.
    #[must_use]
    pub fn app_version(mut self, value: impl Into<String>) -> Self {
        self.app_version = Some(value.into());
        self
    }
    /// Sets or clears `app_version`.
    #[must_use]
    pub fn set_app_version(mut self, value: Option<String>) -> Self {
        self.app_version = value;
        self
    }
    /// Sets `created_at`.
    #[must_use]
    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = value.into();
        self
    }
    /// Sets `current`.
    #[must_use]
    pub fn current(mut self, value: bool) -> Self {
        self.current = value;
        self
    }
    /// Sets `device_os`.
    #[must_use]
    pub fn device_os(mut self, value: impl Into<String>) -> Self {
        self.device_os = Some(value.into());
        self
    }
    /// Sets or clears `device_os`.
    #[must_use]
    pub fn set_device_os(mut self, value: Option<String>) -> Self {
        self.device_os = value;
        self
    }
    /// Sets `device_type`.
    #[must_use]
    pub fn device_type(mut self, value: impl Into<String>) -> Self {
        self.device_type = Some(value.into());
        self
    }
    /// Sets or clears `device_type`.
    #[must_use]
    pub fn set_device_type(mut self, value: Option<String>) -> Self {
        self.device_type = value;
        self
    }
    /// Sets `expires_at`.
    #[must_use]
    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }
    /// Sets or clears `expires_at`.
    #[must_use]
    pub fn set_expires_at(mut self, value: Option<String>) -> Self {
        self.expires_at = value;
        self
    }
    /// Sets `id`.
    #[must_use]
    pub fn id(mut self, value: impl Into<SessionId>) -> Self {
        self.id = value.into();
        self
    }
    /// Sets `is_pending_sync_reset`.
    #[must_use]
    pub fn is_pending_sync_reset(mut self, value: bool) -> Self {
        self.is_pending_sync_reset = value;
        self
    }
    /// Sets `updated_at`.
    #[must_use]
    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = value.into();
        self
    }
}

/// `SessionUpdateDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `is_pending_sync_reset` | `bool` |  | Reset pending sync state |
///
/// See: <https://api.immich.app/models/SessionUpdateDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct SessionUpdateDTO {
    /// Reset pending sync state
    #[serde(
        rename = "isPendingSyncReset",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub is_pending_sync_reset: Option<bool>,
}

impl SessionUpdateDTO {
    /// Creates a new [`SessionUpdateDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new() -> Self {
        Self {
            is_pending_sync_reset: None,
        }
    }
    /// Sets `is_pending_sync_reset`.
    #[must_use]
    pub fn is_pending_sync_reset(mut self, value: bool) -> Self {
        self.is_pending_sync_reset = Some(value);
        self
    }
    /// Sets or clears `is_pending_sync_reset`.
    #[must_use]
    pub fn set_is_pending_sync_reset(mut self, value: Option<bool>) -> Self {
        self.is_pending_sync_reset = value;
        self
    }
}
