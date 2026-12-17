use std::fmt::Write;

use super::{HashMap, HashSet, ImportCollector, Path, Result};
use crate::common::assign::item_ident;

pub(super) fn clear_generated_dir(out_dir: &Path) -> Result<()> {
    if !out_dir.exists() {
        return Ok(());
    }
    for entry in std::fs::read_dir(out_dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            std::fs::remove_file(&path)?;
        }
    }
    Ok(())
}

pub(super) fn write_modules(
    out_dir: &Path,
    module_items: &HashMap<String, Vec<syn::Item>>,
    version: &str,
) -> Result<()> {
    let mut type_to_module: HashMap<String, String> = HashMap::new();
    for (id_name, _) in crate::common::id_mapping::ALL_TYPED_IDS {
        type_to_module.insert((*id_name).to_string(), "id".to_string());
    }
    type_to_module.insert("Redact".to_string(), "redact".to_string());
    for (module_path, items) in module_items {
        for item in items {
            if let Some(ident) = item_ident(item) {
                type_to_module.insert(ident, module_path.clone());
            }
        }
    }

    let mut vfs = crate::common::fs_tree::VirtualFs::new("lib.rs");

    for (module_path, items) in module_items {
        if items.is_empty() {
            continue;
        }

        let last_part = module_path.split('/').next_back().unwrap_or(module_path);
        vfs.set_module_doc(module_path, format!("//! `OpenAPI` data models for `{last_part}`.\n"));

        let mut all_items = items.clone();

        // Collect and inject explicit imports for types from other modules
        let mut collector = ImportCollector {
            type_to_module: &type_to_module,
            current_module: module_path,
            used_imports: HashSet::new(),
        };
        for item in &mut all_items {
            syn::visit_mut::VisitMut::visit_item_mut(&mut collector, item);
        }

        let mut sorted_imports: Vec<_> = collector.used_imports.into_iter().collect();
        sorted_imports.sort();

        let mut use_items = Vec::new();
        for (mod_path, ident_str) in sorted_imports {
            let mod_rs = mod_path.replace('/', "::");
            let use_stmt: syn::Item = syn::parse_str(&format!("pub use crate::{mod_rs}::{ident_str};")).unwrap();
            use_items.push(use_stmt);
        }

        use_items.append(&mut all_items);
        all_items = use_items;

        let generated_file = syn::File {
            shebang: None,
            frontmatter: None,
            attrs: vec![],
            items: all_items,
        };

        let code = crate::common::fmt::unparse_with_spacing(&generated_file);
        vfs.add_file(module_path, code);
    }

    vfs.set_module_doc("", "#![doc = include_str!(\"../README.md\")]\n".to_string());
    vfs.add_file("id", render_id_module());
    vfs.add_file("redact", REDACT_RS.to_string());
    let root_content = format!(
        "pub use id::*;\npub use redact::Redact;\n\n/// Target Immich `OpenAPI` version from which these models were generated.\n\
         pub const TARGET_IMMICH_VERSION: &str = \"{version}\";\n"
    );
    vfs.add_module_content("", root_content);

    clear_generated_dir(out_dir)?;
    vfs.write_to_disk(out_dir)?;

    Ok(())
}

pub(super) fn sync_readme_versions(workspace_root: &Path, version: &str) -> Result<()> {
    let updates = [
        (
            workspace_root.join("README.md"),
            "official Immich `OpenAPI` specification (`",
            "`).",
        ),
        (
            workspace_root.join("immich-models/README.md"),
            "Targeted Immich version: **`",
            "`**",
        ),
    ];

    for (path, prefix, suffix) in updates {
        if !path.exists() {
            continue;
        }
        let content = std::fs::read_to_string(&path)?;
        if let Some(updated) = replace_between(&content, prefix, suffix, version)
            && updated != content
        {
            std::fs::write(&path, updated)?;
        }
    }

    Ok(())
}

fn replace_between(content: &str, prefix: &str, suffix: &str, replacement: &str) -> Option<String> {
    let start = content.find(prefix)? + prefix.len();
    let end = start + content[start..].find(suffix)?;
    let mut out = String::with_capacity(content.len());
    out.push_str(&content[..start]);
    out.push_str(replacement);
    out.push_str(&content[end..]);
    Some(out)
}

/// Source of the hand-designed `redact` module (`Redact<T>`), emitted verbatim next to `id.rs`.
///
/// Fields listed in [`crate::common::secrets::SECRET_FIELDS`] are rewritten to `Redact<String>`.
const REDACT_RS: &str = r#"//! Redacting wrapper for secret values.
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
"#;

fn render_id_module() -> String {
    let mut out = String::from(ID_RS_HEADER);
    out.push('\n');
    for (name, doc) in crate::common::id_mapping::ALL_TYPED_IDS {
        let _ = writeln!(out, "define_id!({name}, {doc:?});");
    }
    out
}

const ID_RS_HEADER: &str = r"//! Strongly typed entity identifiers for Immich.
//!
//! Provides zero-cost `#[repr(transparent)]` wrappers around [`uuid::Uuid`] for domain entities
//! such as [`AssetId`], [`AlbumId`], [`UserId`], [`TagId`], and others.
//!
//! Each identifier is `#[serde(transparent)]` and implements [`std::ops::Deref<Target = uuid::Uuid>`]
//! and [`std::borrow::Borrow<uuid::Uuid>`], allowing direct access to UUID methods while preventing
//! accidental ID mixing at compile time.

use std::borrow::Borrow;
use std::fmt;
use std::ops::Deref;
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

macro_rules! define_id {
    ($name:ident, $doc:expr) => {
        #[doc = $doc]
        #[repr(transparent)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// Creates a new strongly typed identifier from a [`Uuid`].
            #[inline]
            #[must_use]
            pub const fn new(uuid: Uuid) -> Self {
                Self(uuid)
            }

            /// Unwraps and returns the inner [`Uuid`].
            #[inline]
            #[must_use]
            pub const fn into_inner(self) -> Uuid {
                self.0
            }

            /// Returns a reference to the inner [`Uuid`].
            #[inline]
            #[must_use]
            pub const fn as_uuid(&self) -> &Uuid {
                &self.0
            }

            /// Parses an identifier from a string slice representing a UUID.
            ///
            /// # Errors
            /// Returns an error if the string is not a valid UUID.
            #[inline]
            pub fn parse_str(s: &str) -> std::result::Result<Self, uuid::Error> {
                Uuid::parse_str(s).map(Self)
            }
        }

        impl Deref for $name {
            type Target = Uuid;

            #[inline]
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }

        impl AsRef<Uuid> for $name {
            #[inline]
            fn as_ref(&self) -> &Uuid {
                &self.0
            }
        }

        impl Borrow<Uuid> for $name {
            #[inline]
            fn borrow(&self) -> &Uuid {
                &self.0
            }
        }

        impl From<Uuid> for $name {
            #[inline]
            fn from(uuid: Uuid) -> Self {
                Self(uuid)
            }
        }

        impl From<&Uuid> for $name {
            #[inline]
            fn from(uuid: &Uuid) -> Self {
                Self(*uuid)
            }
        }

        impl From<&$name> for $name {
            #[inline]
            fn from(id: &$name) -> Self {
                *id
            }
        }

        impl From<$name> for Uuid {
            #[inline]
            fn from(id: $name) -> Self {
                id.0
            }
        }

        impl From<&$name> for Uuid {
            #[inline]
            fn from(id: &$name) -> Self {
                id.0
            }
        }

        impl From<$name> for String {
            #[inline]
            fn from(id: $name) -> Self {
                id.0.to_string()
            }
        }

        impl TryFrom<&str> for $name {
            type Error = uuid::Error;

            #[inline]
            fn try_from(s: &str) -> std::result::Result<Self, Self::Error> {
                Self::parse_str(s)
            }
        }

        impl TryFrom<String> for $name {
            type Error = uuid::Error;

            #[inline]
            fn try_from(s: String) -> std::result::Result<Self, Self::Error> {
                Self::parse_str(&s)
            }
        }

        impl fmt::Display for $name {
            #[inline]
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                fmt::Display::fmt(&self.0, f)
            }
        }

        impl FromStr for $name {
            type Err = uuid::Error;

            #[inline]
            fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
                Self::parse_str(s)
            }
        }
    };
}
";
