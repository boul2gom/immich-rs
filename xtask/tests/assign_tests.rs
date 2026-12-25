mod common;

use std::collections::{BTreeMap, HashMap, HashSet};

use common::real_spec;
use pretty_assertions::assert_eq;
use xtask::common::assign::{RuleTracker, assign_by_name, item_ident, pick_primary_tag};
use xtask::common::id_mapping::resolve_struct_field_id;
use xtask::common::naming::rename_type;
use xtask::common::{camel_to_snake, snake_to_camel};
use xtask::models::ast::{
    strip_json_schema, transform_add_constructors_and_setters, transform_forward_compatible_enums, transform_typed_ids,
};
use xtask::models::openapi::build_schema_tag_map;
use xtask::models::{build_model_index, build_models_ast};

#[test]
fn naming_conventions_preserve_uppercase_dto_and_snake_case_oauth() {
    assert_eq!(rename_type("AlbumResponseDto"), "AlbumResponseDTO");
    assert_eq!(rename_type("AssetMediaResponseDto"), "AssetMediaResponseDTO");
    assert_eq!(rename_type("SystemConfigFFmpegDto"), "ConfigFFmpegDTO");
    assert_eq!(rename_type("SystemConfigOAuthDto"), "ConfigOAuthDTO");
    assert_eq!(rename_type("SystemConfigDto"), "SystemConfigDTO");
    assert_eq!(rename_type("OAuthConfigDto"), "OAuthConfigDTO");
    assert_eq!(camel_to_snake("fileCreatedAt"), "file_created_at");
    assert_eq!(camel_to_snake("oAuth"), "o_auth");
    assert_eq!(camel_to_snake("unlinkOAuthAccount"), "unlink_o_auth_account");
    assert_eq!(snake_to_camel("system_config"), "SystemConfig");
}

#[test]
fn assign_by_name_routes_sysconfig_tags_and_prefixes() {
    let mut schema_tag_map: HashMap<String, HashSet<String>> = HashMap::new();
    schema_tag_map.insert(
        "CustomAlbumPayloadDto".to_string(),
        HashSet::from(["Albums".to_string()]),
    );
    schema_tag_map.insert("OldLegacyDto".to_string(), HashSet::from(["Deprecated".to_string()]));
    schema_tag_map.insert(
        "IntegrityReportDto".to_string(),
        HashSet::from(["Maintenance (admin)".to_string()]),
    );

    let mut rename_map: HashMap<String, String> = HashMap::new();
    rename_map.insert("CustomAlbumPayloadDTO".to_string(), "CustomAlbumPayloadDto".to_string());
    rename_map.insert("OldLegacyDTO".to_string(), "OldLegacyDto".to_string());
    rename_map.insert("IntegrityReportDTO".to_string(), "IntegrityReportDto".to_string());

    let mut tracker = RuleTracker::new();

    assert_eq!(
        assign_by_name("ConfigFFmpegDTO", &schema_tag_map, &rename_map, &mut tracker),
        "system/config/ffmpeg"
    );
    assert_eq!(
        assign_by_name("CustomAlbumPayloadDTO", &schema_tag_map, &rename_map, &mut tracker),
        "albums"
    );
    assert_eq!(
        assign_by_name("IntegrityReportDTO", &schema_tag_map, &rename_map, &mut tracker),
        "admin/maintenance"
    );
    assert_eq!(
        assign_by_name("OldLegacyDTO", &schema_tag_map, &rename_map, &mut tracker),
        "deprecated"
    );
    assert_eq!(
        assign_by_name("TimeBucketAsset", &schema_tag_map, &rename_map, &mut tracker),
        "timeline"
    );
    assert_eq!(
        assign_by_name("FutureBrandNewSchema", &schema_tag_map, &rename_map, &mut tracker),
        "common"
    );
}

#[test]
fn every_model_of_the_spec_is_routed_by_a_rule() {
    let spec = real_spec();
    let schema_tag_map = build_schema_tag_map(&spec);
    let schemas = spec["components"]["schemas"].as_object().expect("schemas");
    let rename_map: HashMap<String, String> = schemas.keys().map(|name| (rename_type(name), name.clone())).collect();

    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let mut unrouted: Vec<String> = file
        .items
        .iter()
        .filter_map(item_ident)
        .filter(|name| {
            let mut tracker = RuleTracker::new();
            assign_by_name(name, &schema_tag_map, &rename_map, &mut tracker);
            tracker.used_tags.is_empty() && tracker.used_sysconfig.is_empty() && tracker.used_prefixes.is_empty()
        })
        .collect();
    unrouted.sort_unstable();

    assert_eq!(
        unrouted,
        Vec::<String>::new(),
        "these types land in `common` for lack of a rule: add their tag or prefix to xtask/src/common/tables.rs"
    );
}

#[test]
fn v4_models_land_in_the_module_of_their_domain() {
    let index = build_model_index(&real_spec(), "v4.0.1").expect("build_model_index must succeed");
    for (name, module) in [
        ("PasskeyResponseDTO", "authentication::passkeys"),
        ("PasskeyAuthenticationFinishResponse", "authentication::passkeys"),
        ("UploadAssetData", "assets::uploads"),
        ("AuthCodeCreateDTO", "authentication"),
        ("AuthCodeExchangeDTO", "authentication"),
        ("AuthCodeResponseDTO", "authentication"),
        ("AppriseTagsResponseDTO", "notifications"),
        ("ValidationIssueDTO", "common"),
        ("ValidationErrorResponseDTO", "common"),
    ] {
        assert_eq!(index[name], format!("immich_models::{module}::{name}"));
    }
}

#[test]
fn every_version_of_a_sync_schema_has_the_same_typed_id() {
    let spec = real_spec();
    let mut ids_by_family: BTreeMap<String, HashSet<Option<&str>>> = BTreeMap::new();
    for (name, schema) in spec["components"]["schemas"].as_object().expect("schemas") {
        let family = name.trim_end_matches(|c: char| c.is_ascii_digit());
        if family.len() < name.len()
            && let Some(family) = family.strip_suffix('V')
            && schema
                .pointer("/properties/id/format")
                .is_some_and(|format| format == "uuid")
        {
            let id = resolve_struct_field_id(&rename_type(name), "id");
            ids_by_family.entry(family.to_string()).or_default().insert(id);
        }
    }

    assert_eq!(ids_by_family["SyncAlbum"], HashSet::from([Some("AlbumId")]));
    for (family, ids) in ids_by_family {
        assert_eq!(ids.len(), 1, "{family}: {ids:?}");
    }
}

#[test]
fn pick_primary_tag_prefers_non_deprecated_alphabetically() {
    let tags = HashSet::from([
        "Deprecated".to_string(),
        "Views".to_string(),
        "Users".to_string(),
        "Albums".to_string(),
    ]);
    assert_eq!(pick_primary_tag(&tags), Some("Albums"));

    let only_deprecated = HashSet::from(["Deprecated".to_string()]);
    assert_eq!(pick_primary_tag(&only_deprecated), Some("Deprecated"));
}

#[test]
fn strip_json_schema_removes_single_and_multiline_details() {
    let mut item: syn::ItemStruct = syn::parse_quote! {
        /// Useful description
        /// <details><summary>JSON schema</summary>{ "type": "string" }</details>
        /// <details><summary>JSON schema</summary>
        /// { "type": "object" }
        /// </details>
        /// Footer doc
        pub struct Sample;
    };

    strip_json_schema(&mut item.attrs);
    assert_eq!(item.attrs.len(), 2);
}

#[test]
fn ast_transforms_generate_lossless_unknown_enums_typed_ids_and_dto_builders() {
    let mut file: syn::File = syn::parse_quote! {
        #[derive(serde::Deserialize, serde::Serialize, Clone, Copy, Debug, PartialEq, Eq)]
        pub enum SampleKind {
            #[serde(rename = "alpha")]
            Alpha,
        }

        impl std::fmt::Display for SampleKind {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match *self {
                    Self::Alpha => f.write_str("alpha"),
                }
            }
        }

        #[derive(serde::Deserialize, serde::Serialize, Clone, Debug, PartialEq)]
        pub struct CreateAlbumDTO {
            #[serde(rename = "albumName")]
            pub album_name: String,
            #[serde(rename = "assetIds", default)]
            pub asset_ids: Vec<uuid::Uuid>,
            pub description: Option<String>,
        }
    };

    transform_typed_ids(&mut file);
    transform_forward_compatible_enums(&mut file);
    transform_add_constructors_and_setters(&mut file);

    let formatted = prettyplease::unparse(&file);
    let compact: String = formatted.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(compact.contains("#[non_exhaustive]"));
    assert!(compact.contains("Unknown(String)"));
    assert!(compact.contains("Self::Unknown(s) => s.as_str()"));
    assert!(compact.contains("pub asset_ids: Vec<AssetId>"));
    assert!(compact.contains("pub fn new(album_name: impl Into<String>) -> Self"));
    assert!(
        compact.contains("pub fn asset_ids( mut self, value: impl IntoIterator<Item = impl Into<AssetId>>, ) -> Self")
            || compact
                .contains("pub fn asset_ids(mut self, value: impl IntoIterator<Item = impl Into<AssetId>>) -> Self"),
        "got:\n{formatted}"
    );
    assert!(compact.contains("pub fn set_description(mut self, value: Option<String>) -> Self"));
}
