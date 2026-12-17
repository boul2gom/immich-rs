//! Canonical list of generated model fields that hold secrets.
//!
//! Every field listed in [`SECRET_FIELDS`] is rewritten by `transform_redact_secrets` from `String` to
//! `immich_models::Redact<String>`, whose `Debug` and `Display` output is always `<redacted>`.
//!
//! The `OpenAPI` specification carries no marker for secrets (no `format: password`, no `writeOnly`), so the
//! list is maintained by hand. `xtask/tests/secrets_guard.rs` fails when a new Immich release adds a field
//! with a secret-looking name that is neither listed here nor reviewed in [`REVIEWED_NON_SECRETS`].
//!
//! Struct names are the final Rust names (after `transform_rename_types`), field names are `snake_case`.
//!
//! ## Considered but not redacted (pending maintainer input)
//!
//! - `OAuthCallbackDTO.url` / `.state`, `OAuthConfigDTO.state` / `.code_challenge`, `OAuthAuthorizeResponseDTO.url`:
//!   the callback URL carries the authorization code and `state` is a CSRF value.
//! - `ServerConfigDTO.map_light_style_url` / `.map_dark_style_url` and `AdminConfigMapDTO.light_style` /
//!   `.dark_style`: map style URLs may embed an API key in the query.
//! - `AdminConfigSmtpTransportDTO.username`: a credential, but not a secret on its own.

/// `(struct name, snake_case field names)` of every field whose value must never appear in `Debug` output.
pub static SECRET_FIELDS: &[(&str, &[&str])] = &[
    ("AdminConfigOAuthDTO", &["client_secret"]),
    ("AdminConfigSmtpTransportDTO", &["password"]),
    ("ApiKeyCreateResponseDTO", &["secret"]),
    ("ChangePasswordDTO", &["password", "new_password"]),
    ("LicenseKeyDTO", &["activation_key", "license_key"]),
    ("LoginCredentialDTO", &["password"]),
    ("LoginResponseDTO", &["access_token"]),
    ("MaintenanceLoginDTO", &["token"]),
    ("OAuthBackchannelLogoutDTO", &["logout_token"]),
    ("OAuthCallbackDTO", &["code_verifier"]),
    ("PinCodeChangeDTO", &["pin_code", "new_pin_code", "password"]),
    ("PinCodeResetDTO", &["pin_code", "password"]),
    ("PinCodeSetupDTO", &["pin_code"]),
    ("SessionCreateResponseDTO", &["token"]),
    ("SessionUnlockDTO", &["pin_code", "password"]),
    ("SharedLinkCreateDTO", &["password"]),
    ("SharedLinkEditDTO", &["password"]),
    ("SharedLinkLoginDTO", &["password"]),
    ("SharedLinkResponseDTO", &["key", "password"]),
    ("SignUpDTO", &["password"]),
    ("SyncAuthUserV1", &["pin_code"]),
    ("SyncAuthUserV2", &["pin_code"]),
    ("UserAdminCreateDTO", &["password", "pin_code"]),
    ("UserAdminUpdateDTO", &["password", "pin_code"]),
    ("UserLicense", &["activation_key", "license_key"]),
    ("UserUpdateMeDTO", &["password"]),
];

/// `(struct name, snake_case field name)` pairs whose name looks secret but that were reviewed and are not.
///
/// Keeps `xtask/tests/secrets_guard.rs` quiet for known false positives.
pub static REVIEWED_NON_SECRETS: &[(&str, &str)] = &[];

/// Returns `true` if `field_snake` of `struct_name` must be wrapped in `Redact`.
#[must_use]
pub fn is_secret_field(struct_name: &str, field_snake: &str) -> bool {
    SECRET_FIELDS
        .iter()
        .any(|(name, fields)| *name == struct_name && fields.contains(&field_snake))
}

/// Returns `true` if the `snake_case` field name looks like it holds a secret.
///
/// Used by the guard test to notice new fields in a newer Immich `OpenAPI` specification.
#[must_use]
pub fn looks_like_secret(field_snake: &str) -> bool {
    const MARKERS: &[&str] = &[
        "password",
        "secret",
        "token",
        "pin_code",
        "api_key",
        "license_key",
        "activation_key",
        "code_verifier",
        "credential",
        "passphrase",
        "private",
    ];
    MARKERS.iter().any(|m| field_snake.contains(m))
}

/// Returns `true` if the `(struct, field)` pair was reviewed and deliberately left unredacted.
#[must_use]
pub fn is_reviewed_non_secret(struct_name: &str, field_snake: &str) -> bool {
    REVIEWED_NON_SECRETS
        .iter()
        .any(|(name, field)| *name == struct_name && *field == field_snake)
}
