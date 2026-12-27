// @generated Made by @boul2gom with `immich-rs` - do not edit by hand.
// Re-run `cargo xtask generate` to update.
#![allow(clippy::option_option, clippy::struct_excessive_bools, clippy::too_many_lines)]

//! Wrapper that keeps secrets out of logs.

use std::fmt;

use serde::{Deserialize, Serialize};

/// A password, token or other secret, which [`Debug`](fmt::Debug) prints as `[REDACTED]`.
///
/// Read it with [`expose`](Self::expose) or [`into_inner`](Self::into_inner), or pass it as it is where an
/// `impl Into<String>` is expected. It is serialized like the value it holds.
///
/// It does not implement [`Display`](fmt::Display): `format!("Bearer {token}")` does not compile, instead of sending a
/// placeholder to a server.
///
/// ```
/// use immich_models::Redact;
///
/// let password: Redact<String> = "hunter2".into();
/// assert_eq!(format!("{password:?}"), "[REDACTED]");
/// assert_eq!(password.expose(), "hunter2");
/// assert!(password == "hunter2");
/// ```
///
/// ```compile_fail,E0277
/// let token = immich_models::Redact::new("hunter2");
/// format!("Bearer {token}");
/// ```
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Redact<T>(T);

impl<T> Redact<T> {
    /// Wraps a secret.
    #[inline]
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self(value)
    }

    /// Returns a reference to the secret.
    #[inline]
    #[must_use]
    pub const fn expose(&self) -> &T {
        &self.0
    }

    /// Unwraps and returns the secret.
    #[inline]
    #[must_use]
    pub fn into_inner(self) -> T {
        self.0
    }
}

impl<T> fmt::Debug for Redact<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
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

impl From<Redact<String>> for String {
    #[inline]
    fn from(secret: Redact<String>) -> Self {
        secret.0
    }
}

impl PartialEq<str> for Redact<String> {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for Redact<String> {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}
