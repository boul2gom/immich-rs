use std::collections::BTreeMap;

use anyhow::{Context, Result};

use super::openapi;

/// Groups the endpoints by the client module of their tag.
///
/// # Errors
/// Returns an error if an endpoint has no tag, or one without a module.
pub fn split_endpoints(endpoints: Vec<openapi::EndpointDef>) -> Result<BTreeMap<String, Vec<openapi::EndpointDef>>> {
    let mut by_module: BTreeMap<String, Vec<openapi::EndpointDef>> = BTreeMap::new();
    for ep in endpoints {
        let route = format!("{} {}", ep.method, ep.path);
        let tag = ep
            .tags
            .iter()
            .find(|&tag| tag != "Deprecated")
            .or_else(|| ep.tags.first())
            .with_context(|| format!("{route}: the endpoint has no tag"))?;
        let (_, module) = crate::common::tables::TAG_MODULE
            .iter()
            .find(|(known, _)| known == tag)
            .with_context(|| format!("{route}: tag `{tag}` has no module in xtask/src/common/tables.rs"))?;
        by_module.entry((*module).to_string()).or_default().push(ep);
    }
    Ok(by_module)
}
