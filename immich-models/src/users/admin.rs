// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! `OpenAPI` data models for `admin`.

pub use crate::activities::UserAvatarColor;

/// `UserAdminCreateDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `avatar_color` | [`UserAvatarColor`] |  |  |
/// | `email` | [`String`](::std::string::String) | ✓ | User email (pattern: `` ^[\p{L}\p{M}\p{N}.!#$%&'*+/=?^_`{\|}~-]+@[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?(?:\.[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?)*$ ``) |
/// | `is_admin` | `bool` |  | Grant admin privileges |
/// | `name` | [`String`](::std::string::String) | ✓ | User name |
/// | `notify` | `bool` |  | Send notification email |
/// | `password` | [`String`](::std::string::String) |  | User password (required unless `OAuth` is enabled) |
/// | `pin_code` | [`String`](::std::string::String) |  | PIN code (pattern: `^\d{6}$`) |
/// | `quota_size_in_bytes` | `i64` |  | Storage quota in bytes |
/// | `should_change_password` | `bool` |  | Require password change on next login |
/// | `storage_label` | [`String`](::std::string::String) |  | Storage label |
///
/// See: <https://api.immich.app/models/UserAdminCreateDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct UserAdminCreateDTO {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    /// User email (pattern: `` ^[\p{L}\p{M}\p{N}.!#$%&'*+/=?^_`{|}~-]+@[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?(?:\.[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?)*$ ``) (required)
    pub email: String,
    /// Grant admin privileges
    #[serde(rename = "isAdmin", default, skip_serializing_if = "::std::option::Option::is_none")]
    pub is_admin: Option<bool>,
    /// User name (required)
    pub name: Option<String>,
    /// Send notification email
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub notify: Option<bool>,
    /// User password (required unless `OAuth` is enabled)
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub password: Option<String>,
    /// PIN code (pattern: `^\d{6}$`)
    #[serde(
        rename = "pinCode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub pin_code: Option<Option<String>>,
    /// Storage quota in bytes
    #[serde(
        rename = "quotaSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub quota_size_in_bytes: Option<Option<i64>>,
    /// Require password change on next login
    #[serde(
        rename = "shouldChangePassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub should_change_password: Option<bool>,
    /// Storage label
    #[serde(
        rename = "storageLabel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub storage_label: Option<Option<String>>,
}

impl ::std::fmt::Debug for UserAdminCreateDTO {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("UserAdminCreateDTO")
            .field("avatar_color", &self.avatar_color)
            .field("email", &self.email)
            .field("is_admin", &self.is_admin)
            .field("name", &self.name)
            .field("notify", &self.notify)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field(
                "pin_code",
                &self.pin_code.as_ref().map(|value| value.as_ref().map(|_| "[REDACTED]")),
            )
            .field("quota_size_in_bytes", &self.quota_size_in_bytes)
            .field("should_change_password", &self.should_change_password)
            .field("storage_label", &self.storage_label)
            .finish()
    }
}

impl UserAdminCreateDTO {
    /// Creates a new [`UserAdminCreateDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(email: impl Into<String>) -> Self {
        Self {
            avatar_color: None,
            email: email.into(),
            is_admin: None,
            name: None,
            notify: None,
            password: None,
            pin_code: None,
            quota_size_in_bytes: None,
            should_change_password: None,
            storage_label: None,
        }
    }
    /// Sets `avatar_color`.
    #[must_use]
    pub fn avatar_color(mut self, value: UserAvatarColor) -> Self {
        self.avatar_color = Some(Some(value));
        self
    }
    /// Sets `avatar_color`, or leaves it out of the request when `None`. Use [`avatar_color_null`](Self::avatar_color_null) to send `null`.
    #[must_use]
    pub fn set_avatar_color(mut self, value: Option<UserAvatarColor>) -> Self {
        self.avatar_color = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `avatar_color`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn avatar_color_null(mut self) -> Self {
        self.avatar_color = Some(None);
        self
    }
    /// Sets `email`.
    #[must_use]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = value.into();
        self
    }
    /// Sets `is_admin`.
    #[must_use]
    pub fn is_admin(mut self, value: bool) -> Self {
        self.is_admin = Some(value);
        self
    }
    /// Sets or clears `is_admin`.
    #[must_use]
    pub fn set_is_admin(mut self, value: Option<bool>) -> Self {
        self.is_admin = value;
        self
    }
    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
    /// Sets or clears `name`.
    #[must_use]
    pub fn set_name(mut self, value: Option<String>) -> Self {
        self.name = value;
        self
    }
    /// Sets `notify`.
    #[must_use]
    pub fn notify(mut self, value: bool) -> Self {
        self.notify = Some(value);
        self
    }
    /// Sets or clears `notify`.
    #[must_use]
    pub fn set_notify(mut self, value: Option<bool>) -> Self {
        self.notify = value;
        self
    }
    /// Sets `password`.
    #[must_use]
    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }
    /// Sets or clears `password`.
    #[must_use]
    pub fn set_password(mut self, value: Option<String>) -> Self {
        self.password = value;
        self
    }
    /// Sets `pin_code`.
    #[must_use]
    pub fn pin_code(mut self, value: impl Into<String>) -> Self {
        self.pin_code = Some(Some(value.into()));
        self
    }
    /// Sets `pin_code`, or leaves it out of the request when `None`. Use [`pin_code_null`](Self::pin_code_null) to send `null`.
    #[must_use]
    pub fn set_pin_code(mut self, value: Option<String>) -> Self {
        self.pin_code = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `pin_code`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn pin_code_null(mut self) -> Self {
        self.pin_code = Some(None);
        self
    }
    /// Sets `quota_size_in_bytes`.
    #[must_use]
    pub fn quota_size_in_bytes(mut self, value: i64) -> Self {
        self.quota_size_in_bytes = Some(Some(value));
        self
    }
    /// Sets `quota_size_in_bytes`, or leaves it out of the request when `None`. Use [`quota_size_in_bytes_null`](Self::quota_size_in_bytes_null) to send `null`.
    #[must_use]
    pub fn set_quota_size_in_bytes(mut self, value: Option<i64>) -> Self {
        self.quota_size_in_bytes = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `quota_size_in_bytes`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn quota_size_in_bytes_null(mut self) -> Self {
        self.quota_size_in_bytes = Some(None);
        self
    }
    /// Sets `should_change_password`.
    #[must_use]
    pub fn should_change_password(mut self, value: bool) -> Self {
        self.should_change_password = Some(value);
        self
    }
    /// Sets or clears `should_change_password`.
    #[must_use]
    pub fn set_should_change_password(mut self, value: Option<bool>) -> Self {
        self.should_change_password = value;
        self
    }
    /// Sets `storage_label`.
    #[must_use]
    pub fn storage_label(mut self, value: impl Into<String>) -> Self {
        self.storage_label = Some(Some(value.into()));
        self
    }
    /// Sets `storage_label`, or leaves it out of the request when `None`. Use [`storage_label_null`](Self::storage_label_null) to send `null`.
    #[must_use]
    pub fn set_storage_label(mut self, value: Option<String>) -> Self {
        self.storage_label = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `storage_label`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn storage_label_null(mut self) -> Self {
        self.storage_label = Some(None);
        self
    }
}

/// `UserAdminDeleteDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `force` | `bool` |  | Force delete even if user has assets |
///
/// See: <https://api.immich.app/models/UserAdminDeleteDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct UserAdminDeleteDTO {
    /// Force delete even if user has assets
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub force: Option<bool>,
}

impl UserAdminDeleteDTO {
    /// Creates a new [`UserAdminDeleteDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new() -> Self {
        Self { force: None }
    }
    /// Sets `force`.
    #[must_use]
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }
    /// Sets or clears `force`.
    #[must_use]
    pub fn set_force(mut self, value: Option<bool>) -> Self {
        self.force = value;
        self
    }
}

/// `UserAdminUpdateDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `avatar_color` | [`UserAvatarColor`] |  |  |
/// | `email` | [`String`](::std::string::String) |  | User email (pattern: `` ^[\p{L}\p{M}\p{N}.!#$%&'*+/=?^_`{\|}~-]+@[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?(?:\.[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?)*$ ``) |
/// | `is_admin` | `bool` |  | Grant admin privileges |
/// | `name` | [`String`](::std::string::String) |  | User name |
/// | `password` | [`String`](::std::string::String) |  | User password |
/// | `pin_code` | [`String`](::std::string::String) |  | PIN code (pattern: `^\d{6}$`) |
/// | `quota_size_in_bytes` | `i64` |  | Storage quota in bytes |
/// | `should_change_password` | `bool` |  | Require password change on next login |
/// | `storage_label` | [`String`](::std::string::String) |  | Storage label |
///
/// See: <https://api.immich.app/models/UserAdminUpdateDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct UserAdminUpdateDTO {
    #[serde(
        rename = "avatarColor",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub avatar_color: Option<Option<UserAvatarColor>>,
    /// User email (pattern: `` ^[\p{L}\p{M}\p{N}.!#$%&'*+/=?^_`{|}~-]+@[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?(?:\.[\p{L}\p{N}](?:[\p{L}\p{M}\p{N}-]{0,61}[\p{L}\p{M}\p{N}])?)*$ ``)
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub email: Option<String>,
    /// Grant admin privileges
    #[serde(rename = "isAdmin", default, skip_serializing_if = "::std::option::Option::is_none")]
    pub is_admin: Option<bool>,
    /// User name
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub name: Option<Option<String>>,
    /// User password
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub password: Option<String>,
    /// PIN code (pattern: `^\d{6}$`)
    #[serde(
        rename = "pinCode",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub pin_code: Option<Option<String>>,
    /// Storage quota in bytes
    #[serde(
        rename = "quotaSizeInBytes",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub quota_size_in_bytes: Option<Option<i64>>,
    /// Require password change on next login
    #[serde(
        rename = "shouldChangePassword",
        default,
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub should_change_password: Option<bool>,
    /// Storage label
    #[serde(
        rename = "storageLabel",
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::serde_helpers::double_option"
    )]
    pub storage_label: Option<Option<String>>,
}

impl ::std::fmt::Debug for UserAdminUpdateDTO {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.debug_struct("UserAdminUpdateDTO")
            .field("avatar_color", &self.avatar_color)
            .field("email", &self.email)
            .field("is_admin", &self.is_admin)
            .field("name", &self.name)
            .field("password", &self.password.as_ref().map(|_| "[REDACTED]"))
            .field(
                "pin_code",
                &self.pin_code.as_ref().map(|value| value.as_ref().map(|_| "[REDACTED]")),
            )
            .field("quota_size_in_bytes", &self.quota_size_in_bytes)
            .field("should_change_password", &self.should_change_password)
            .field("storage_label", &self.storage_label)
            .finish()
    }
}

impl UserAdminUpdateDTO {
    /// Creates a new [`UserAdminUpdateDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new() -> Self {
        Self {
            avatar_color: None,
            email: None,
            is_admin: None,
            name: None,
            password: None,
            pin_code: None,
            quota_size_in_bytes: None,
            should_change_password: None,
            storage_label: None,
        }
    }
    /// Sets `avatar_color`.
    #[must_use]
    pub fn avatar_color(mut self, value: UserAvatarColor) -> Self {
        self.avatar_color = Some(Some(value));
        self
    }
    /// Sets `avatar_color`, or leaves it out of the request when `None`. Use [`avatar_color_null`](Self::avatar_color_null) to send `null`.
    #[must_use]
    pub fn set_avatar_color(mut self, value: Option<UserAvatarColor>) -> Self {
        self.avatar_color = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `avatar_color`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn avatar_color_null(mut self) -> Self {
        self.avatar_color = Some(None);
        self
    }
    /// Sets `email`.
    #[must_use]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }
    /// Sets or clears `email`.
    #[must_use]
    pub fn set_email(mut self, value: Option<String>) -> Self {
        self.email = value;
        self
    }
    /// Sets `is_admin`.
    #[must_use]
    pub fn is_admin(mut self, value: bool) -> Self {
        self.is_admin = Some(value);
        self
    }
    /// Sets or clears `is_admin`.
    #[must_use]
    pub fn set_is_admin(mut self, value: Option<bool>) -> Self {
        self.is_admin = value;
        self
    }
    /// Sets `name`.
    #[must_use]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(Some(value.into()));
        self
    }
    /// Sets `name`, or leaves it out of the request when `None`. Use [`name_null`](Self::name_null) to send `null`.
    #[must_use]
    pub fn set_name(mut self, value: Option<String>) -> Self {
        self.name = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `name`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn name_null(mut self) -> Self {
        self.name = Some(None);
        self
    }
    /// Sets `password`.
    #[must_use]
    pub fn password(mut self, value: impl Into<String>) -> Self {
        self.password = Some(value.into());
        self
    }
    /// Sets or clears `password`.
    #[must_use]
    pub fn set_password(mut self, value: Option<String>) -> Self {
        self.password = value;
        self
    }
    /// Sets `pin_code`.
    #[must_use]
    pub fn pin_code(mut self, value: impl Into<String>) -> Self {
        self.pin_code = Some(Some(value.into()));
        self
    }
    /// Sets `pin_code`, or leaves it out of the request when `None`. Use [`pin_code_null`](Self::pin_code_null) to send `null`.
    #[must_use]
    pub fn set_pin_code(mut self, value: Option<String>) -> Self {
        self.pin_code = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `pin_code`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn pin_code_null(mut self) -> Self {
        self.pin_code = Some(None);
        self
    }
    /// Sets `quota_size_in_bytes`.
    #[must_use]
    pub fn quota_size_in_bytes(mut self, value: i64) -> Self {
        self.quota_size_in_bytes = Some(Some(value));
        self
    }
    /// Sets `quota_size_in_bytes`, or leaves it out of the request when `None`. Use [`quota_size_in_bytes_null`](Self::quota_size_in_bytes_null) to send `null`.
    #[must_use]
    pub fn set_quota_size_in_bytes(mut self, value: Option<i64>) -> Self {
        self.quota_size_in_bytes = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `quota_size_in_bytes`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn quota_size_in_bytes_null(mut self) -> Self {
        self.quota_size_in_bytes = Some(None);
        self
    }
    /// Sets `should_change_password`.
    #[must_use]
    pub fn should_change_password(mut self, value: bool) -> Self {
        self.should_change_password = Some(value);
        self
    }
    /// Sets or clears `should_change_password`.
    #[must_use]
    pub fn set_should_change_password(mut self, value: Option<bool>) -> Self {
        self.should_change_password = value;
        self
    }
    /// Sets `storage_label`.
    #[must_use]
    pub fn storage_label(mut self, value: impl Into<String>) -> Self {
        self.storage_label = Some(Some(value.into()));
        self
    }
    /// Sets `storage_label`, or leaves it out of the request when `None`. Use [`storage_label_null`](Self::storage_label_null) to send `null`.
    #[must_use]
    pub fn set_storage_label(mut self, value: Option<String>) -> Self {
        self.storage_label = value.map(Some);
        self
    }
    /// Sends an explicit `null` for `storage_label`, which clears it (or matches unset values in search filters).
    #[must_use]
    pub fn storage_label_null(mut self) -> Self {
        self.storage_label = Some(None);
        self
    }
}
