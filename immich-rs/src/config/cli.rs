//! Configuration loaders supporting environment variables, `@immich/cli` YAML, and `immich-go` TOML/YAML/JSON.

#[cfg(all(feature = "cli-config", not(target_arch = "wasm32")))]
use crate::error::{Error, Result};

/// Attempts to resolve the base URL and API key using a custom environment variable lookup function.
#[must_use]
pub fn resolve_from_env_with(lookup: impl Fn(&str) -> Option<String>) -> Option<(String, String)> {
    let non_empty = |v: String| (!v.trim().is_empty()).then_some(v);

    let url = lookup("IMMICH_INSTANCE_URL")
        .and_then(non_empty)
        .or_else(|| lookup("IMMICH_BASE_URL").and_then(non_empty))
        .or_else(|| lookup("IMMICH_URL").and_then(non_empty))
        .or_else(|| lookup("IMMICH_SERVER_URL").and_then(non_empty))?;

    let key = lookup("IMMICH_API_KEY").and_then(non_empty)?;

    Some((url.trim().to_string(), key.trim().to_string()))
}

/// Attempts to resolve the base URL and API key from standard environment variables.
///
/// Inspects the following URL variables in order:
/// 1. `IMMICH_INSTANCE_URL`
/// 2. `IMMICH_BASE_URL`
/// 3. `IMMICH_URL`
/// 4. `IMMICH_SERVER_URL`
///
/// And inspects `IMMICH_API_KEY` for authentication.
#[must_use]
pub fn resolve_from_env() -> Option<(String, String)> {
    resolve_from_env_with(|key| std::env::var(key).ok())
}

#[cfg(all(feature = "cli-config", not(target_arch = "wasm32")))]
mod cli_impl {
    use std::fmt::Display;
    use std::io::ErrorKind;
    use std::path::{Path, PathBuf};

    use serde::Deserialize;
    use serde::de::DeserializeOwned;

    use super::{Error, Result, resolve_from_env_with};

    const IMMICH_GO_FILE_NAMES: [&str; 4] = ["immich-go.toml", "immich-go.yaml", "immich-go.yml", "immich-go.json"];

    #[derive(Deserialize)]
    struct ImmichCliConfig {
        #[serde(alias = "instanceUrl", alias = "instance_url", alias = "url")]
        instance_url: Option<String>,
        #[serde(alias = "apiKey", alias = "api_key", alias = "key")]
        api_key: Option<String>,
    }

    #[derive(Deserialize)]
    struct ImmichGoConfig {
        #[serde(alias = "server", alias = "url", alias = "instance_url", alias = "instanceUrl")]
        server: Option<String>,
        #[serde(alias = "api-key", alias = "apiKey", alias = "api_key", alias = "key")]
        api_key: Option<String>,
    }

    /// What a configuration file provides, once read without error.
    enum ConfigFile {
        Absent,
        MissingCredentials,
        Credentials(String, String),
    }

    impl ConfigFile {
        fn new(url: Option<String>, key: Option<String>) -> Self {
            let non_empty = |v: String| Some(v.trim().to_string()).filter(|v| !v.is_empty());
            match (url.and_then(non_empty), key.and_then(non_empty)) {
                (Some(url), Some(key)) => Self::Credentials(url, key),
                _ => Self::MissingCredentials,
            }
        }
    }

    fn user_home() -> Option<PathBuf> {
        std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
    }

    /// Resolves configuration from the official `@immich/cli` auth file.
    ///
    /// Checks `$IMMICH_CONFIG_DIR/auth.yml` if set, otherwise `~/.config/immich/auth.yml`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if the file is missing, unreadable, malformed or without credentials.
    pub fn resolve_from_immich_cli() -> Result<(String, String)> {
        let custom_dir = std::env::var_os("IMMICH_CONFIG_DIR").map(PathBuf::from);
        resolve_from_immich_cli_in(custom_dir.as_deref(), user_home().as_deref())
    }

    /// Resolves `@immich/cli` configuration from explicit directories.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if the file is missing, unreadable, malformed or without credentials.
    pub fn resolve_from_immich_cli_in(custom_dir: Option<&Path>, home_dir: Option<&Path>) -> Result<(String, String)> {
        let Some(auth_path) = immich_cli_path(custom_dir, home_dir) else {
            return Err(Error::Validation("could not determine user home directory".into()));
        };

        match read_immich_cli_file(&auth_path)? {
            ConfigFile::Credentials(url, key) => Ok((url, key)),
            ConfigFile::MissingCredentials => Err(Error::Validation(format!(
                "missing or empty instanceUrl or apiKey in {}",
                auth_path.display()
            ))),
            ConfigFile::Absent => Err(Error::Validation(format!(
                "@immich/cli configuration file not found at {}",
                auth_path.display()
            ))),
        }
    }

    fn immich_cli_path(custom_dir: Option<&Path>, home_dir: Option<&Path>) -> Option<PathBuf> {
        custom_dir
            .map(|dir| dir.join("auth.yml"))
            .or_else(|| home_dir.map(|home| home.join(".config").join("immich").join("auth.yml")))
    }

    /// Reads a file, or returns `None` if it does not exist.
    fn read_if_present(path: &Path) -> Result<Option<String>> {
        match std::fs::read_to_string(path) {
            Ok(content) => Ok(Some(content)),
            Err(e) if matches!(e.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(None),
            Err(e) => Err(Error::Validation(format!("failed to read {}: {e}", path.display()))),
        }
    }

    /// Leaves out the parser's own message: it quotes the file, which holds the API key.
    fn parse_error(path: &Path, position: Option<(impl Display, impl Display)>) -> Error {
        let position = position.map_or_else(String::new, |(line, column)| {
            format!(" at line {line}, column {column}")
        });
        Error::Validation(format!(
            "failed to parse {}: invalid syntax, field type or repeated field{position}",
            path.display()
        ))
    }

    fn parse_toml<T: DeserializeOwned>(path: &Path, content: &str) -> Result<T> {
        toml::from_str(content).map_err(|e| {
            let before = e.span().and_then(|span| content.get(..span.start));
            let position = before.map(|before| {
                let line_start = before.rfind('\n').map_or(0, |newline| newline + 1);
                (
                    before.matches('\n').count() + 1,
                    before[line_start..].chars().count() + 1,
                )
            });
            parse_error(path, position)
        })
    }

    fn parse_yaml<T: DeserializeOwned>(path: &Path, content: &str) -> Result<T> {
        serde_saphyr::from_str(content).map_err(|e| parse_error(path, e.location().map(|l| (l.line(), l.column()))))
    }

    fn parse_json<T: DeserializeOwned>(path: &Path, content: &str) -> Result<T> {
        serde_json::from_str(content).map_err(|e| parse_error(path, Some((e.line(), e.column()))))
    }

    fn read_immich_cli_file(path: &Path) -> Result<ConfigFile> {
        let Some(content) = read_if_present(path)? else {
            return Ok(ConfigFile::Absent);
        };
        let config: ImmichCliConfig = parse_yaml(path, &content)?;
        Ok(ConfigFile::new(config.instance_url, config.api_key))
    }

    fn read_immich_go_file(path: &Path) -> Result<ConfigFile> {
        let Some(content) = read_if_present(path)? else {
            return Ok(ConfigFile::Absent);
        };
        let config: ImmichGoConfig = match path.extension().and_then(|ext| ext.to_str()) {
            Some("toml") => parse_toml(path, &content)?,
            Some("yaml" | "yml") => parse_yaml(path, &content)?,
            _ => parse_json(path, &content)?,
        };
        Ok(ConfigFile::new(config.server, config.api_key))
    }

    /// Lists the possible `immich-go` files of the local directory, `.` by default.
    fn local_immich_go_paths(local_dir: Option<&Path>) -> impl Iterator<Item = PathBuf> {
        let dir = local_dir.unwrap_or_else(|| Path::new("."));
        IMMICH_GO_FILE_NAMES.iter().map(move |name| dir.join(name))
    }

    /// Lists the possible `immich-go` files of the user configuration directory, `~/.config/immich-go/`.
    fn global_immich_go_paths(home_dir: Option<&Path>) -> impl Iterator<Item = PathBuf> {
        let dir = home_dir.map(|home| home.join(".config").join("immich-go"));
        dir.into_iter()
            .flat_map(|dir| IMMICH_GO_FILE_NAMES.iter().map(move |name| dir.join(name)))
    }

    /// Resolves configuration from `immich-go` files in the current directory or user config directory.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if no file is found, or if the first one found is unreadable, malformed or without
    /// credentials.
    pub fn resolve_from_immich_go() -> Result<(String, String)> {
        resolve_from_immich_go_in(None, user_home().as_deref())
    }

    /// Resolves `immich-go` configuration from explicit local and user home directories.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if no file is found, or if the first one found is unreadable, malformed or without
    /// credentials.
    pub fn resolve_from_immich_go_in(local_dir: Option<&Path>, home_dir: Option<&Path>) -> Result<(String, String)> {
        for path in local_immich_go_paths(local_dir).chain(global_immich_go_paths(home_dir)) {
            match read_immich_go_file(&path)? {
                ConfigFile::Credentials(url, key) => return Ok((url, key)),
                ConfigFile::MissingCredentials => {
                    return Err(Error::Validation(format!(
                        "missing or empty server or api-key in {}",
                        path.display()
                    )));
                }
                ConfigFile::Absent => {}
            }
        }

        Err(Error::Validation(
            "no immich-go configuration file found in current directory or ~/.config/immich-go/".into(),
        ))
    }

    /// Cascades through environment variables, local `immich-go` configuration, global `@immich/cli` auth,
    /// and global `immich-go` configuration.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if a configuration file read before credentials are found is unreadable or
    /// malformed, or if no source provides credentials. A file without credentials is skipped.
    pub fn resolve_env_or_config() -> Result<(String, String)> {
        let custom_cli_dir = std::env::var_os("IMMICH_CONFIG_DIR").map(PathBuf::from);
        resolve_env_or_config_with(
            |key| std::env::var(key).ok(),
            custom_cli_dir.as_deref(),
            None,
            user_home().as_deref(),
        )
    }

    /// Cascades through custom environment lookup and directory paths.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Validation`] if a configuration file read before credentials are found is unreadable or
    /// malformed, or if no source provides credentials. A file without credentials is skipped.
    pub fn resolve_env_or_config_with(
        env_lookup: impl Fn(&str) -> Option<String>,
        cli_dir: Option<&Path>,
        local_go_dir: Option<&Path>,
        home_dir: Option<&Path>,
    ) -> Result<(String, String)> {
        // 1. Environment variables
        if let Some(creds) = resolve_from_env_with(env_lookup) {
            return Ok(creds);
        }

        // 2. Local immich-go file in current directory
        for path in local_immich_go_paths(local_go_dir) {
            if let ConfigFile::Credentials(url, key) = read_immich_go_file(&path)? {
                return Ok((url, key));
            }
        }

        // 3. Global @immich/cli config (~/.config/immich/auth.yml)
        if let Some(path) = immich_cli_path(cli_dir, home_dir)
            && let ConfigFile::Credentials(url, key) = read_immich_cli_file(&path)?
        {
            return Ok((url, key));
        }

        // 4. Global immich-go config (~/.config/immich-go/)
        for path in global_immich_go_paths(home_dir) {
            if let ConfigFile::Credentials(url, key) = read_immich_go_file(&path)? {
                return Ok((url, key));
            }
        }

        Err(Error::Validation(
            "no Immich configuration found: set IMMICH_INSTANCE_URL and IMMICH_API_KEY, or run `@immich/cli login`, or configure `immich-go.toml`".into(),
        ))
    }
}

#[cfg(all(feature = "cli-config", not(target_arch = "wasm32")))]
pub use cli_impl::*;
