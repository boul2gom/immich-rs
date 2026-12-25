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
const SECRET_SCHEMA_PROPERTIES: [(&str, &str); 10] = [
    ("SharedLinkResponseDto", "key"),
    ("OAuthCallbackDto", "url"),
    ("OAuthCallbackDto", "state"),
    ("OAuthConfigDto", "state"),
    ("OAuthAuthorizeResponseDto", "url"),
    ("SharedLinkCreateDto", "slug"),
    ("SharedLinkEditDto", "slug"),
    ("SharedLinkResponseDto", "slug"),
    // Free-form objects: the first may hold the licence key, the second the temporary password of a new account.
    ("SyncUserMetadataV1", "value"),
    ("QueueJobResponseDto", "data"),
];

/// Whether a property holds a secret that `Debug` must not print. Both names are the `OpenAPI` ones.
#[must_use]
pub fn is_secret_field(schema: &str, property: &str) -> bool {
    SECRET_PROPERTIES.contains(&property) || SECRET_SCHEMA_PROPERTIES.contains(&(schema, property))
}
