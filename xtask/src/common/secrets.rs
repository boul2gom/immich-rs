/// Properties holding a secret in every schema.
const SECRET_PROPERTIES: [&str; 12] = [
    "password",
    "newPassword",
    "pinCode",
    "newPinCode",
    "accessToken",
    "token",
    "logout_token",
    "secret",
    "clientSecret",
    "codeVerifier",
    "licenseKey",
    "activationKey",
];

/// `(schema, property)` pairs holding a secret under a name that is harmless in other schemas.
const SECRET_SCHEMA_PROPERTIES: [(&str, &str); 16] = [
    ("SharedLinkResponseDto", "key"),
    ("OAuthCallbackDto", "url"),
    ("OAuthCallbackDto", "state"),
    ("OAuthConfigDto", "state"),
    ("OAuthAuthorizeResponseDto", "url"),
    ("SharedLinkCreateDto", "slug"),
    ("SharedLinkEditDto", "slug"),
    ("SharedLinkResponseDto", "slug"),
    // Free-form object that may hold the temporary password of a new account.
    ("QueueJobResponseDto", "data"),
    ("AuthCodeResponseDto", "code"),
    ("AuthCodeExchangeDto", "code"),
    // Apprise URLs embed the tokens of the services they notify.
    ("AppriseNotificationsResponse", "urls"),
    ("AppriseNotificationsUpdate", "urls"),
    // On an Apprise server without a password, the ID alone gives access to the URLs it stores.
    ("AdminConfigAppriseDto", "configId"),
    // Any configuration value, passwords included.
    ("AdminConfigFieldDto", "value"),
    ("AdminConfigFieldSourceDto", "value"),
];

/// Whether a property holds a secret that `Debug` must not print. Both names are the `OpenAPI` ones.
#[must_use]
pub fn is_secret_field(schema: &str, property: &str) -> bool {
    SECRET_PROPERTIES.contains(&property)
        || SECRET_SCHEMA_PROPERTIES.contains(&(schema, property))
        // Free-form object that may hold the licence key, in every version of the sync schema.
        || (property == "value" && schema.starts_with("SyncUserMetadataV"))
}
