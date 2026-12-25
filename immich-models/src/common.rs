// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! `OpenAPI` data models for `common`.

pub use crate::albums::{AlbumUserRole, AssetOrder};
pub use crate::people::{PersonUsersDeleteDTO, PersonUsersDeleteItem, PersonUsersResponseDTO, PersonUsersResponseItem};
pub use crate::search::SearchOrderField;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// CQ mode
#[non_exhaustive]
pub enum CqMode {
    Auto,
    Cqp,
    Icq,
    /// Unknown value returned by a newer version of the Immich server.
    Unknown(String),
}

impl CqMode {
    /// Returns the wire string representation of this enum value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Cqp => "cqp",
            Self::Icq => "icq",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl ::std::fmt::Display for CqMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for CqMode {
    fn from(value: &str) -> Self {
        match value {
            "auto" => Self::Auto,
            "cqp" => Self::Cqp,
            "icq" => Self::Icq,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for CqMode {
    fn from(value: String) -> Self {
        match value.as_str() {
            "auto" => Self::Auto,
            "cqp" => Self::Cqp,
            "icq" => Self::Icq,
            _ => Self::Unknown(value),
        }
    }
}

impl From<&String> for CqMode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl ::std::str::FromStr for CqMode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl ::serde::Serialize for CqMode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for CqMode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct EnumVisitor;
        impl ::serde::de::Visitor<'_> for EnumVisitor {
            type Value = CqMode;
            fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(CqMode::from(value))
            }
            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(CqMode::from(value))
            }
        }
        deserializer.deserialize_str(EnumVisitor)
    }
}

impl From<PersonUsersDeleteDTO> for Vec<PersonUsersDeleteItem> {
    fn from(value: PersonUsersDeleteDTO) -> Self {
        value.0
    }
}

impl From<PersonUsersResponseDTO> for Vec<PersonUsersResponseItem> {
    fn from(value: PersonUsersResponseDTO) -> Self {
        value.0
    }
}

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
/// Transcode hardware acceleration
#[non_exhaustive]
pub enum TranscodeHwAccel {
    Nvenc,
    Qsv,
    Vaapi,
    Rkmpp,
    Disabled,
    /// Unknown value returned by a newer version of the Immich server.
    Unknown(String),
}

impl TranscodeHwAccel {
    /// Returns the wire string representation of this enum value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Nvenc => "nvenc",
            Self::Qsv => "qsv",
            Self::Vaapi => "vaapi",
            Self::Rkmpp => "rkmpp",
            Self::Disabled => "disabled",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl ::std::fmt::Display for TranscodeHwAccel {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for TranscodeHwAccel {
    fn from(value: &str) -> Self {
        match value {
            "nvenc" => Self::Nvenc,
            "qsv" => Self::Qsv,
            "vaapi" => Self::Vaapi,
            "rkmpp" => Self::Rkmpp,
            "disabled" => Self::Disabled,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for TranscodeHwAccel {
    fn from(value: String) -> Self {
        match value.as_str() {
            "nvenc" => Self::Nvenc,
            "qsv" => Self::Qsv,
            "vaapi" => Self::Vaapi,
            "rkmpp" => Self::Rkmpp,
            "disabled" => Self::Disabled,
            _ => Self::Unknown(value),
        }
    }
}

impl From<&String> for TranscodeHwAccel {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl ::std::str::FromStr for TranscodeHwAccel {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl ::serde::Serialize for TranscodeHwAccel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for TranscodeHwAccel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct EnumVisitor;
        impl ::serde::de::Visitor<'_> for EnumVisitor {
            type Value = TranscodeHwAccel;
            fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(TranscodeHwAccel::from(value))
            }
            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(TranscodeHwAccel::from(value))
            }
        }
        deserializer.deserialize_str(EnumVisitor)
    }
}

/// `ValidationErrorResponseDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `errors` | [`Vec<ValidationIssueDTO>`](crate::common::ValidationIssueDTO) | ✓ | Validation issues |
/// | `message` | [`String`](::std::string::String) | ✓ | Error message |
///
/// See: <https://api.immich.app/models/ValidationErrorResponseDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct ValidationErrorResponseDTO {
    /// Validation issues (required)
    pub errors: Vec<ValidationIssueDTO>,
    /// Error message (required)
    pub message: String,
}

impl ValidationErrorResponseDTO {
    /// Creates a new [`ValidationErrorResponseDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(errors: impl IntoIterator<Item = ValidationIssueDTO>, message: impl Into<String>) -> Self {
        Self {
            errors: errors.into_iter().collect(),
            message: message.into(),
        }
    }
    /// Sets `errors`.
    #[must_use]
    pub fn errors(mut self, value: impl IntoIterator<Item = ValidationIssueDTO>) -> Self {
        self.errors = value.into_iter().collect();
        self
    }
    /// Sets `message`.
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}

/// Format that failed, for `invalid_format`
///
/// See: <https://api.immich.app/models/ValidationFormat>
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum ValidationFormat {
    Email,
    Url,
    Uuid,
    Date,
    Datetime,
    Regex,
    /// Unknown value returned by a newer version of the Immich server.
    Unknown(String),
}

impl ValidationFormat {
    /// Returns the wire string representation of this enum value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::Email => "email",
            Self::Url => "url",
            Self::Uuid => "uuid",
            Self::Date => "date",
            Self::Datetime => "datetime",
            Self::Regex => "regex",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl ::std::fmt::Display for ValidationFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for ValidationFormat {
    fn from(value: &str) -> Self {
        match value {
            "email" => Self::Email,
            "url" => Self::Url,
            "uuid" => Self::Uuid,
            "date" => Self::Date,
            "datetime" => Self::Datetime,
            "regex" => Self::Regex,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ValidationFormat {
    fn from(value: String) -> Self {
        match value.as_str() {
            "email" => Self::Email,
            "url" => Self::Url,
            "uuid" => Self::Uuid,
            "date" => Self::Date,
            "datetime" => Self::Datetime,
            "regex" => Self::Regex,
            _ => Self::Unknown(value),
        }
    }
}

impl From<&String> for ValidationFormat {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl ::std::str::FromStr for ValidationFormat {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl ::serde::Serialize for ValidationFormat {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for ValidationFormat {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct EnumVisitor;
        impl ::serde::de::Visitor<'_> for EnumVisitor {
            type Value = ValidationFormat;
            fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(ValidationFormat::from(value))
            }
            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(ValidationFormat::from(value))
            }
        }
        deserializer.deserialize_str(EnumVisitor)
    }
}

/// Zod issue code
///
/// See: <https://api.immich.app/models/ValidationIssueCode>
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[non_exhaustive]
pub enum ValidationIssueCode {
    InvalidType,
    InvalidValue,
    InvalidUnion,
    InvalidElement,
    InvalidKey,
    InvalidFormat,
    TooSmall,
    TooBig,
    NotMultipleOf,
    UnrecognizedKeys,
    Custom,
    /// Unknown value returned by a newer version of the Immich server.
    Unknown(String),
}

impl ValidationIssueCode {
    /// Returns the wire string representation of this enum value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::InvalidType => "invalid_type",
            Self::InvalidValue => "invalid_value",
            Self::InvalidUnion => "invalid_union",
            Self::InvalidElement => "invalid_element",
            Self::InvalidKey => "invalid_key",
            Self::InvalidFormat => "invalid_format",
            Self::TooSmall => "too_small",
            Self::TooBig => "too_big",
            Self::NotMultipleOf => "not_multiple_of",
            Self::UnrecognizedKeys => "unrecognized_keys",
            Self::Custom => "custom",
            Self::Unknown(s) => s.as_str(),
        }
    }
}

impl ::std::fmt::Display for ValidationIssueCode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl From<&str> for ValidationIssueCode {
    fn from(value: &str) -> Self {
        match value {
            "invalid_type" => Self::InvalidType,
            "invalid_value" => Self::InvalidValue,
            "invalid_union" => Self::InvalidUnion,
            "invalid_element" => Self::InvalidElement,
            "invalid_key" => Self::InvalidKey,
            "invalid_format" => Self::InvalidFormat,
            "too_small" => Self::TooSmall,
            "too_big" => Self::TooBig,
            "not_multiple_of" => Self::NotMultipleOf,
            "unrecognized_keys" => Self::UnrecognizedKeys,
            "custom" => Self::Custom,
            other => Self::Unknown(other.to_owned()),
        }
    }
}

impl From<String> for ValidationIssueCode {
    fn from(value: String) -> Self {
        match value.as_str() {
            "invalid_type" => Self::InvalidType,
            "invalid_value" => Self::InvalidValue,
            "invalid_union" => Self::InvalidUnion,
            "invalid_element" => Self::InvalidElement,
            "invalid_key" => Self::InvalidKey,
            "invalid_format" => Self::InvalidFormat,
            "too_small" => Self::TooSmall,
            "too_big" => Self::TooBig,
            "not_multiple_of" => Self::NotMultipleOf,
            "unrecognized_keys" => Self::UnrecognizedKeys,
            "custom" => Self::Custom,
            _ => Self::Unknown(value),
        }
    }
}

impl From<&String> for ValidationIssueCode {
    fn from(value: &String) -> Self {
        Self::from(value.as_str())
    }
}

impl ::std::str::FromStr for ValidationIssueCode {
    type Err = ::std::convert::Infallible;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Ok(Self::from(value))
    }
}

impl ::serde::Serialize for ValidationIssueCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: ::serde::Serializer,
    {
        serializer.serialize_str(self.as_str())
    }
}

impl<'de> ::serde::Deserialize<'de> for ValidationIssueCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: ::serde::Deserializer<'de>,
    {
        struct EnumVisitor;
        impl ::serde::de::Visitor<'_> for EnumVisitor {
            type Value = ValidationIssueCode;
            fn expecting(&self, formatter: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                formatter.write_str("a string")
            }
            fn visit_str<E>(self, value: &str) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(ValidationIssueCode::from(value))
            }
            fn visit_string<E>(self, value: String) -> Result<Self::Value, E>
            where
                E: ::serde::de::Error,
            {
                Ok(ValidationIssueCode::from(value))
            }
        }
        deserializer.deserialize_str(EnumVisitor)
    }
}

/// `ValidationIssueDTO`
///
/// | Field | Type | Required | Description |
/// |-------|------|:--------:|-------------|
/// | `code` | [`ValidationIssueCode`] | ✓ |  |
/// | `exact` | `bool` |  | Whether the value must equal the minimum/maximum (fixed length) |
/// | `format` | [`ValidationFormat`] |  |  |
/// | `inclusive` | `bool` |  | Whether the minimum or maximum is allowed itself |
/// | `maximum` | `f64` |  | Maximum, for `too_big` |
/// | `message` | [`String`](::std::string::String) | ✓ | English error message |
/// | `minimum` | `f64` |  | Minimum, for `too_small` |
/// | `path` | [`Vec<String>`](::std::string::String) | ✓ | Path to the failed field, array indices as strings |
///
/// See: <https://api.immich.app/models/ValidationIssueDto>
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, PartialEq, PartialOrd)]
#[non_exhaustive]
pub struct ValidationIssueDTO {
    /// (required)
    pub code: ValidationIssueCode,
    /// Whether the value must equal the minimum/maximum (fixed length)
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub exact: Option<bool>,
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub format: Option<ValidationFormat>,
    /// Whether the minimum or maximum is allowed itself
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub inclusive: Option<bool>,
    /// Maximum, for `too_big`
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub maximum: Option<f64>,
    /// English error message (required)
    pub message: String,
    /// Minimum, for `too_small`
    #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
    pub minimum: Option<f64>,
    /// Path to the failed field, array indices as strings (required)
    pub path: Vec<String>,
}

impl ValidationIssueDTO {
    /// Creates a new [`ValidationIssueDTO`].
    #[must_use]
    #[allow(clippy::too_many_arguments, clippy::fn_params_excessive_bools, clippy::similar_names)]
    pub fn new(
        code: ValidationIssueCode,
        message: impl Into<String>,
        path: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            code,
            exact: None,
            format: None,
            inclusive: None,
            maximum: None,
            message: message.into(),
            minimum: None,
            path: path.into_iter().map(Into::into).collect(),
        }
    }
    /// Sets `code`.
    #[must_use]
    pub fn code(mut self, value: ValidationIssueCode) -> Self {
        self.code = value;
        self
    }
    /// Sets `exact`.
    #[must_use]
    pub fn exact(mut self, value: bool) -> Self {
        self.exact = Some(value);
        self
    }
    /// Sets or clears `exact`.
    #[must_use]
    pub fn set_exact(mut self, value: Option<bool>) -> Self {
        self.exact = value;
        self
    }
    /// Sets `format`.
    #[must_use]
    pub fn format(mut self, value: ValidationFormat) -> Self {
        self.format = Some(value);
        self
    }
    /// Sets or clears `format`.
    #[must_use]
    pub fn set_format(mut self, value: Option<ValidationFormat>) -> Self {
        self.format = value;
        self
    }
    /// Sets `inclusive`.
    #[must_use]
    pub fn inclusive(mut self, value: bool) -> Self {
        self.inclusive = Some(value);
        self
    }
    /// Sets or clears `inclusive`.
    #[must_use]
    pub fn set_inclusive(mut self, value: Option<bool>) -> Self {
        self.inclusive = value;
        self
    }
    /// Sets `maximum`.
    #[must_use]
    pub fn maximum(mut self, value: f64) -> Self {
        self.maximum = Some(value);
        self
    }
    /// Sets or clears `maximum`.
    #[must_use]
    pub fn set_maximum(mut self, value: Option<f64>) -> Self {
        self.maximum = value;
        self
    }
    /// Sets `message`.
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
    /// Sets `minimum`.
    #[must_use]
    pub fn minimum(mut self, value: f64) -> Self {
        self.minimum = Some(value);
        self
    }
    /// Sets or clears `minimum`.
    #[must_use]
    pub fn set_minimum(mut self, value: Option<f64>) -> Self {
        self.minimum = value;
        self
    }
    /// Sets `path`.
    #[must_use]
    pub fn path(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.path = value.into_iter().map(Into::into).collect();
        self
    }
}

/// Generation of default values for serde.
#[allow(clippy::missing_panics_doc)]
pub mod defaults {
    #[must_use]
    pub fn default_bool<const V: bool>() -> bool {
        V
    }
    #[must_use]
    pub fn default_nzu64<T, const V: u64>() -> T
    where
        T: TryFrom<::std::num::NonZeroU64>,
        <T as ::std::convert::TryFrom<::std::num::NonZeroU64>>::Error: ::std::fmt::Debug,
    {
        T::try_from(::std::num::NonZeroU64::try_from(V).unwrap()).unwrap()
    }
    #[must_use]
    pub fn album_user_add_dto_role() -> super::AlbumUserRole {
        super::AlbumUserRole::Editor
    }
    #[must_use]
    pub fn search_order_direction() -> super::AssetOrder {
        super::AssetOrder::Desc
    }
    #[must_use]
    pub fn search_order_field() -> super::SearchOrderField {
        super::SearchOrderField::FileCreatedAt
    }
}

/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    #[derive(Clone, PartialEq, Eq)]
    pub struct ConversionError(pub ::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
