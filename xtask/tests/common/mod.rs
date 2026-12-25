use std::path::Path;

use serde_json::Value;

/// The committed `OpenAPI` spec, the one the crates are generated from.
pub(crate) fn real_spec() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-api/immich-openapi-specs.json");
    let raw = std::fs::read_to_string(path).expect("the OpenAPI spec must be readable");
    serde_json::from_str(&raw).expect("the OpenAPI spec must be valid JSON")
}
