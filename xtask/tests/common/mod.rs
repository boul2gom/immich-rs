use std::path::Path;

use serde_json::Value;
use xtask::common::spec::load_openapi_spec;

/// The committed `OpenAPI` spec, read the way the generator reads it.
pub(crate) fn real_spec() -> Value {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (spec, _) = load_openapi_spec(&root).expect("the OpenAPI spec must load");
    spec
}
