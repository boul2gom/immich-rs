#[cfg(all(feature = "cli-config", not(target_arch = "wasm32")))]
mod tests {
    use std::path::{Path, PathBuf};

    use immich_rs::Error;
    use immich_rs::config::cli::{resolve_env_or_config_with, resolve_from_immich_cli_in, resolve_from_immich_go_in};
    use tempfile::tempdir;

    #[test]
    fn parse_immich_cli_yaml_auth() {
        let dir = tempdir().unwrap();
        let auth_file = dir.path().join("auth.yml");

        std::fs::write(
            &auth_file,
            r#"
instanceUrl: "https://photos.cli.example.com/api"
apiKey: "cli-secret-api-key"
"#,
        )
        .unwrap();

        let res = resolve_from_immich_cli_in(Some(dir.path()), None).unwrap();
        assert_eq!(res.0, "https://photos.cli.example.com/api");
        assert_eq!(res.1, "cli-secret-api-key");
    }

    #[test]
    fn parse_immich_go_toml_config() {
        let dir = tempdir().unwrap();
        let config_file = dir.path().join("immich-go.toml");

        std::fs::write(
            &config_file,
            r#"
server = "https://go.example.com/api"
api-key = "go-secret-token"
"#,
        )
        .unwrap();

        let res = resolve_from_immich_go_in(Some(dir.path()), None).unwrap();
        assert_eq!(res.0, "https://go.example.com/api");
        assert_eq!(res.1, "go-secret-token");
    }

    #[test]
    fn parse_immich_go_yaml_config() {
        let dir = tempdir().unwrap();
        let config_file = dir.path().join("immich-go.yaml");

        std::fs::write(
            &config_file,
            r#"
server: "https://go.yaml.example.com/api"
apiKey: "yaml-secret-token"
"#,
        )
        .unwrap();

        let res = resolve_from_immich_go_in(Some(dir.path()), None).unwrap();
        assert_eq!(res.0, "https://go.yaml.example.com/api");
        assert_eq!(res.1, "yaml-secret-token");
    }

    #[test]
    fn cascade_precedence_env_overrides_files() {
        let dir = tempdir().unwrap();
        let go_file = dir.path().join("immich-go.toml");
        std::fs::write(
            &go_file,
            r#"
server = "https://file.example.com/api"
api-key = "file-key"
"#,
        )
        .unwrap();

        // Environment lookup returns higher-priority values
        let env_lookup = |key: &str| match key {
            "IMMICH_INSTANCE_URL" => Some("https://env.example.com/api".to_string()),
            "IMMICH_API_KEY" => Some("env-key".to_string()),
            _ => None,
        };

        let res = resolve_env_or_config_with(env_lookup, None, Some(dir.path()), None).unwrap();

        assert_eq!(res.0, "https://env.example.com/api");
        assert_eq!(res.1, "env-key");
    }

    #[test]
    fn cascade_precedence_local_go_overrides_global_cli() {
        let dir = tempdir().unwrap();
        let local_go = dir.path().join("local");
        std::fs::create_dir_all(&local_go).unwrap();
        std::fs::write(
            local_go.join("immich-go.toml"),
            "server = \"https://local.example.com/api\"\napi-key = \"local-key\"",
        )
        .unwrap();

        let global_cli = dir.path().join("global_cli");
        std::fs::create_dir_all(&global_cli).unwrap();
        std::fs::write(
            global_cli.join("auth.yml"),
            "instanceUrl: \"https://global.example.com/api\"\napiKey: \"global-key\"",
        )
        .unwrap();

        let env_lookup = |_key: &str| None;

        let res = resolve_env_or_config_with(env_lookup, Some(&global_cli), Some(&local_go), None).unwrap();

        // Local immich-go should win over global CLI
        assert_eq!(res.0, "https://local.example.com/api");
        assert_eq!(res.1, "local-key");
    }

    #[test]
    fn cascade_reports_validation_error_when_all_missing() {
        let dir = tempdir().unwrap();
        let empty_dir = dir.path().join("empty");
        std::fs::create_dir_all(&empty_dir).unwrap();

        let env_lookup = |_key: &str| None;

        let res = resolve_env_or_config_with(env_lookup, Some(&empty_dir), Some(&empty_dir), Some(&empty_dir));

        assert!(res.is_err());
        assert!(res.unwrap_err().to_string().contains("no Immich configuration found"));
    }

    #[test]
    fn cli_config_trims_whitespace_from_url_and_keys() {
        let dir = tempdir().unwrap();
        let go_file = dir.path().join("immich-go.toml");
        std::fs::write(
            &go_file,
            "server = '  https://untrimmed.immich.app/api  '\napiKey = '  my-key  '\n",
        )
        .unwrap();

        let (server, key) = resolve_from_immich_go_in(Some(dir.path()), None).unwrap();
        assert_eq!(server, "https://untrimmed.immich.app/api");
        assert_eq!(key, "my-key");
    }

    #[test]
    fn cli_config_reports_error_on_corrupted_config_file() {
        let dir = tempdir().unwrap();
        let bad_file = dir.path().join("immich-go.toml");
        std::fs::write(&bad_file, "INVALID_TOML:::@@@{{{").unwrap();

        let res = resolve_from_immich_go_in(Some(dir.path()), None);
        assert!(res.is_err());
        assert!(res.unwrap_err().to_string().contains("failed to parse"));
    }

    /// Writes `content` to `dir/name`, creating `dir`, and returns the file path.
    fn write_config(dir: &Path, name: &str, content: &str) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        // Windows accepts `/` but prints `\`: rebuilding the path makes it comparable with the one of the errors.
        let path: PathBuf = dir.join(name).components().collect();
        std::fs::write(&path, content).unwrap();
        path
    }

    fn no_env(_key: &str) -> Option<String> {
        None
    }

    fn credentials(url: &str, key: &str) -> (String, String) {
        (url.to_owned(), key.to_owned())
    }

    const VALID_AUTH_YML: &str = "instanceUrl: https://cli.example.com/api\napiKey: cli-key\n";

    fn assert_validation_error_names(err: &Error, path: &Path) {
        assert!(matches!(err, Error::Validation(_)), "unexpected error kind: {err:?}");
        assert!(err.to_string().contains(&path.display().to_string()), "{err}");
    }

    #[test]
    fn cascade_reports_malformed_local_go_file_even_when_cli_auth_is_valid() {
        let dir = tempdir().unwrap();
        let bad_file = write_config(dir.path(), "immich-go.toml", "server = [unclosed");
        write_config(dir.path(), "auth.yml", VALID_AUTH_YML);

        let err = resolve_env_or_config_with(no_env, Some(dir.path()), Some(dir.path()), None).unwrap_err();

        assert_validation_error_names(&err, &bad_file);
    }

    #[test]
    fn cascade_reports_malformed_global_files() {
        for name in [".config/immich/auth.yml", ".config/immich-go/immich-go.yaml"] {
            let home = tempdir().unwrap();
            let empty = tempdir().unwrap();
            let path = home.path().join(name);
            let bad_file = write_config(
                path.parent().unwrap(),
                path.file_name().unwrap().to_str().unwrap(),
                "a: [b",
            );

            let err = resolve_env_or_config_with(no_env, None, Some(empty.path()), Some(home.path())).unwrap_err();

            assert_validation_error_names(&err, &bad_file);
        }
    }

    #[test]
    fn cascade_reports_unreadable_file() {
        let dir = tempdir().unwrap();
        // A directory exists but cannot be read as a file, on every platform and for every user.
        let unreadable = dir.path().join("immich-go.yml");
        std::fs::create_dir(&unreadable).unwrap();
        write_config(dir.path(), "auth.yml", VALID_AUTH_YML);

        let err = resolve_env_or_config_with(no_env, Some(dir.path()), Some(dir.path()), None).unwrap_err();

        assert_validation_error_names(&err, &unreadable);
    }

    #[test]
    fn cascade_skips_go_file_without_credentials() {
        for content in [
            "",
            "concurrent-tasks = 4\n",
            "server = 'https://go.example.com'\n",
            "api-key = 'go-key'\n",
            "server = 'https://go.example.com'\napi-key = '  '\n",
        ] {
            let dir = tempdir().unwrap();
            write_config(dir.path(), "immich-go.toml", content);
            write_config(dir.path(), "auth.yml", VALID_AUTH_YML);

            let res = resolve_env_or_config_with(no_env, Some(dir.path()), Some(dir.path()), None).unwrap();

            assert_eq!(
                res,
                credentials("https://cli.example.com/api", "cli-key"),
                "{content:?}"
            );
        }
    }

    #[test]
    fn cascade_reaches_global_go_file_when_earlier_files_lack_credentials() {
        for auth_yml in [
            "",
            "# logged out\n",
            "instanceUrl: https://cli.example.com/api\napiKey:\n",
        ] {
            let home = tempdir().unwrap();
            let local = tempdir().unwrap();
            let global_go = home.path().join(".config/immich-go");
            write_config(local.path(), "immich-go.toml", "concurrent-tasks = 4\n");
            write_config(&home.path().join(".config/immich"), "auth.yml", auth_yml);
            write_config(&global_go, "immich-go.toml", "concurrent-tasks = 4\n");
            write_config(
                &global_go,
                "immich-go.json",
                r#"{"server": "https://go.example.com/api", "api-key": "go-key"}"#,
            );

            let res = resolve_env_or_config_with(no_env, None, Some(local.path()), Some(home.path())).unwrap();

            assert_eq!(res, credentials("https://go.example.com/api", "go-key"), "{auth_yml:?}");
        }
    }

    #[test]
    fn cascade_skips_cli_auth_when_its_folder_is_a_plain_file() {
        let home = tempdir().unwrap();
        let empty = tempdir().unwrap();
        write_config(&home.path().join(".config"), "immich", "not a folder");
        write_config(
            &home.path().join(".config/immich-go"),
            "immich-go.toml",
            "server = 'https://go.example.com/api'\napi-key = 'go-key'\n",
        );

        let res = resolve_env_or_config_with(no_env, None, Some(empty.path()), Some(home.path())).unwrap();

        assert_eq!(res, credentials("https://go.example.com/api", "go-key"));
    }

    /// `@immich/cli` 3.x writes `url` and `key`.
    #[test]
    fn cli_auth_accepts_fields_written_by_current_cli() {
        let dir = tempdir().unwrap();
        write_config(
            dir.path(),
            "auth.yml",
            "url: https://photos.example.com/api\nkey: cli-key\n",
        );

        let res = resolve_from_immich_cli_in(Some(dir.path()), None).unwrap();

        assert_eq!(res, credentials("https://photos.example.com/api", "cli-key"));
    }

    #[test]
    fn cascade_uses_env_without_reading_malformed_file() {
        let dir = tempdir().unwrap();
        write_config(dir.path(), "immich-go.toml", "server = [unclosed");
        let env_lookup = |key: &str| match key {
            "IMMICH_INSTANCE_URL" => Some("https://env.example.com/api".to_string()),
            "IMMICH_API_KEY" => Some("env-key".to_string()),
            _ => None,
        };

        let res = resolve_env_or_config_with(env_lookup, Some(dir.path()), Some(dir.path()), None).unwrap();

        assert_eq!(res, credentials("https://env.example.com/api", "env-key"));
    }

    #[test]
    fn parse_errors_give_path_and_position_without_file_content() {
        // (file name, content, expected position); then wrong field types, then a field given under two names.
        let cases = [
            (
                "immich-go.toml",
                "server = 'https://x'\napi-key = hunter2\n",
                "line 2, column 11",
            ),
            ("immich-go.yaml", "server: https://x\napi-key: \"hunter2\n", "line "),
            (
                "immich-go.json",
                "{\"server\": \"https://x\",\n\"api-key\": hunter2}",
                "line 2, column 12",
            ),
            (
                "immich-go.toml",
                "server = 'é'\napi-key = { hunter2 = 1 }\n",
                "line 2, column 11",
            ),
            (
                "immich-go.yaml",
                "server: https://x\napi-key: [hunter2]\n",
                "line 2, column ",
            ),
            ("immich-go.json", "{\"api-key\": [\"hunter2\"]}", "line 1, column "),
            ("immich-go.yaml", "server: https://x\nurl: hunter2\n", "repeated field"),
        ];
        for (name, content, position) in cases {
            let dir = tempdir().unwrap();
            let path = write_config(dir.path(), name, content);

            let err = resolve_from_immich_go_in(Some(dir.path()), None).unwrap_err();

            assert_validation_error_names(&err, &path);
            let message = err.to_string();
            assert!(message.contains(position), "{message}");
            assert!(!format!("{message} {err:?}").contains("hunter2"), "{err:?}");
        }
    }

    #[test]
    fn numeric_api_key_is_reported_without_its_value() {
        for (name, content) in [
            ("immich-go.toml", "server = 'https://x'\napi-key = 13371337\n"),
            ("immich-go.json", r#"{"server": "https://x", "api-key": 13371337}"#),
        ] {
            let dir = tempdir().unwrap();
            let path = write_config(dir.path(), name, content);

            let err = resolve_env_or_config_with(no_env, Some(dir.path()), Some(dir.path()), None).unwrap_err();

            assert_validation_error_names(&err, &path);
            assert!(!err.to_string().contains("13371337"), "{err}");
        }
    }

    #[test]
    fn cli_auth_parse_error_does_not_quote_api_key() {
        let dir = tempdir().unwrap();
        let path = write_config(dir.path(), "auth.yml", "instanceUrl: https://x\napiKey: \"hunter2\n");

        let err = resolve_from_immich_cli_in(Some(dir.path()), None).unwrap_err();

        assert_validation_error_names(&err, &path);
        assert!(!err.to_string().contains("hunter2"), "{err}");
    }

    #[test]
    fn direct_resolvers_reject_file_without_credentials() {
        let dir = tempdir().unwrap();
        let go_file = write_config(dir.path(), "immich-go.toml", "api-key = 'hunter2'\n");
        let auth_file = write_config(dir.path(), "auth.yml", "apiKey: hunter2\n");

        let go_err = resolve_from_immich_go_in(Some(dir.path()), None).unwrap_err();
        let cli_err = resolve_from_immich_cli_in(Some(dir.path()), None).unwrap_err();

        assert_validation_error_names(&go_err, &go_file);
        assert_validation_error_names(&cli_err, &auth_file);
        assert!(!format!("{go_err}{cli_err}").contains("hunter2"));
    }
}
