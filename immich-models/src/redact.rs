// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::struct_excessive_bools, clippy::too_many_lines)]

//! Redacting wrapper for secret values.
//!
//! [`Redact<T>`] holds a credential such as a password, an access token, or an API secret.
//! Its [`Debug`](std::fmt::Debug) and [`Display`](std::fmt::Display) implementations never print the
//! wrapped value, so secrets cannot leak through `{:?}`, `{}`, `dbg!`, panic messages, or tracing fields
//! that format a model. Use [`Redact::expose`] to read the value on purpose.

use std::borrow::Cow;
use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Placeholder printed instead of a secret by [`fmt::Debug`] and [`fmt::Display`].
pub const REDACTED: &str = "<redacted>";

/// A secret value whose [`Debug`](fmt::Debug) and [`Display`](fmt::Display) output is always `<redacted>`.
///
/// `Redact<T>` is `#[repr(transparent)]` and `#[serde(transparent)]`: it is (de)serialized exactly like
/// `T`, so the wire format is unchanged. It also implements `Clone`, `Default`, `PartialEq`, `Eq`,
/// `PartialOrd`, `Ord`, and `Hash` whenever `T` does.
///
/// There is deliberately no `Deref` implementation, so reading the secret is always explicit.
///
/// # Examples
///
/// ```
/// use immich_models::Redact;
///
/// let password = Redact::new(String::from("hunter2"));
///
/// assert_eq!(format!("{password:?}"), "<redacted>");
/// assert_eq!(format!("{password}"), "<redacted>");
/// assert_eq!(password.expose().as_str(), "hunter2");
///
/// // Conversions from the plain value work as expected.
/// let from_str: Redact<String> = "hunter2".into();
/// assert_eq!(password, from_str);
/// ```
///
/// # Security note
///
/// `Redact` keeps secrets out of logs and debug output only. [`Serialize`] still writes the real value,
/// because requests must carry it. The wrapped value is not zeroized on drop and comparisons are
/// not constant-time.
#[repr(transparent)]
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Redact<T>(T);

impl<T> Redact<T> {
    /// Wraps a secret value.
    #[inline]
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Returns a reference to the secret value. This is the only way to read it.
    #[inline]
    #[must_use]
    pub const fn expose(&self) -> &T {
        &self.0
    }

    /// Unwraps and returns the secret value.
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Debug for Redact<T> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

impl<T> fmt::Display for Redact<T> {
    #[inline]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

impl<T> From<T> for Redact<T> {
    #[inline]
    fn from(value: T) -> Self {
        Self(value)
    }
}

impl From<&str> for Redact<String> {
    #[inline]
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<&String> for Redact<String> {
    #[inline]
    fn from(value: &String) -> Self {
        Self(value.clone())
    }
}

impl From<Cow<'_, str>> for Redact<String> {
    #[inline]
    fn from(value: Cow<'_, str>) -> Self {
        Self(value.into_owned())
    }
}

impl From<Box<str>> for Redact<String> {
    #[inline]
    fn from(value: Box<str>) -> Self {
        Self(value.into_string())
    }
}

impl<T: FromStr> FromStr for Redact<T> {
    type Err = T::Err;

    #[inline]
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse().map(Self)
    }
}
