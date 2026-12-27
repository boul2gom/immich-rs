use std::collections::HashMap;

use xtask::client::ast::emit_client_module;
use xtask::client::openapi::{BodyDef, BodyKind, EndpointDef, ParamDef, ParamLocation};
use xtask::models::ast::{
    transform_add_constructors_and_setters, transform_forward_compatible_enums, transform_rename_types,
    transform_typed_ids,
};

#[test]
fn codegen_models_ast_transforms_match_snapshot() {
    let mut file: syn::File = syn::parse_quote! {
        #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub enum ReactionType {
            #[serde(rename = "comment")]
            Comment,
            #[serde(rename = "like")]
            Like,
        }

        #[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, PartialEq, Eq)]
        pub struct ActivityCreateDto {
            #[serde(rename = "albumId")]
            pub album_id: ::uuid::Uuid,
            #[serde(rename = "assetId", default, skip_serializing_if = "::std::option::Option::is_none")]
            pub asset_id: Option<::uuid::Uuid>,
            #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
            pub comment: Option<String>,
            #[serde(rename = "type")]
            pub type_: ReactionType,
        }
    };

    let mut rename_map = HashMap::new();
    transform_rename_types(&mut file, &mut rename_map);
    transform_typed_ids(&mut file);
    transform_forward_compatible_enums(&mut file);
    transform_add_constructors_and_setters(&mut file);

    let rendered = prettyplease::unparse(&file);
    insta::assert_snapshot!("models_ast_enum_and_dto", rendered);
}

#[test]
fn codegen_client_builder_and_urlencoded_endpoint_match_snapshot() {
    let endpoints = vec![
        EndpointDef {
            description: None,
            responses_docs: vec![("200".to_string(), "Asset details".to_string())],
            operation_id: "getAssetInfo".to_string(),
            method: "get".to_string(),
            path: "/assets/{id}".to_string(),
            tags: vec!["Assets".to_string()],
            summary: Some("Retrieve an asset".to_string()),
            params: vec![
                ParamDef {
                    description: Some("Asset identifier".to_string()),
                    name: "id".to_string(),
                    in_: ParamLocation::Path,
                    required: true,
                    rust_type: "uuid::Uuid".to_string(),
                    is_array: false,
                },
                ParamDef {
                    description: Some("Optional share key".to_string()),
                    name: "key".to_string(),
                    in_: ParamLocation::Query,
                    required: false,
                    rust_type: "String".to_string(),
                    is_array: false,
                },
            ],
            body: None,
            response_type: Some("AssetResponseDTO".to_string()),
            paginator: None,
            is_raw_response: false,
            deprecated: false,
            deprecated_since: None,
        },
        EndpointDef {
            description: None,
            responses_docs: vec![("200".to_string(), "Back-channel logout".to_string())],
            operation_id: "logoutOAuth".to_string(),
            method: "post".to_string(),
            path: "/oauth/backchannel-logout".to_string(),
            tags: vec!["Assets".to_string()],
            summary: Some("Back-channel OAuth logout".to_string()),
            params: vec![],
            body: Some(BodyDef {
                rust_type: "OAuthLogoutDTO".to_string(),
                kind: BodyKind::FormUrlEncoded,
                has_cursor: false,
            }),
            response_type: None,
            paginator: None,
            is_raw_response: false,
            deprecated: false,
            deprecated_since: None,
        },
    ];

    let mut type_map = HashMap::new();
    type_map.insert(
        "AssetResponseDTO".to_string(),
        "immich_models::assets::AssetResponseDTO".to_string(),
    );
    type_map.insert(
        "OAuthLogoutDTO".to_string(),
        "immich_models::authentication::OAuthLogoutDTO".to_string(),
    );

    let tokens = emit_client_module("assets", &endpoints, &["faces".to_string()], &type_map);
    let file: syn::File = syn::parse2(tokens).expect("generated tokens must parse as valid Rust AST");
    let rendered = prettyplease::unparse(&file);
    insta::assert_snapshot!("client_ast_builder_and_subclient", rendered);
}

fn item_derive_names(attrs: &[syn::Attribute]) -> Vec<String> {
    let mut names = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("derive") {
            continue;
        }
        attr.parse_nested_meta(|meta| {
            if let Some(last) = meta.path.segments.last() {
                names.push(last.ident.to_string());
            }
            Ok(())
        })
        .expect("valid #[derive(...)] attribute");
    }
    names
}

fn assert_derives(item_name: &str, derives: &[String], required: &[&str], forbidden: &[&str]) {
    for trait_name in required {
        assert!(
            derives.iter().any(|d| d == trait_name),
            "{item_name} should derive {trait_name}: {derives:?}"
        );
    }
    for trait_name in forbidden {
        assert!(
            !derives.iter().any(|d| d == trait_name),
            "{item_name} must not derive {trait_name}: {derives:?}"
        );
    }
}

fn sample_typify_pipeline_spec() -> serde_json::Value {
    serde_json::json!({
        "openapi": "3.0.0",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": {},
        "components": {
            "schemas": {
                "ReactionType": { "type": "string", "enum": ["comment", "like"] },
                "ReactionHolder": {
                    "type": "object",
                    "required": ["kind"],
                    "properties": { "kind": { "$ref": "#/components/schemas/ReactionType" } }
                },
                "CropParams": {
                    "type": "object",
                    "required": ["width"],
                    "properties": { "width": { "type": "integer", "format": "int64" } }
                },
                "RotateParams": {
                    "type": "object",
                    "required": ["angle"],
                    "properties": { "angle": { "type": "integer", "format": "int64" } }
                },
                "ActionParams": {
                    "oneOf": [
                        { "$ref": "#/components/schemas/CropParams" },
                        { "$ref": "#/components/schemas/RotateParams" }
                    ]
                },
                "ActionItem": {
                    "type": "object",
                    "required": ["params"],
                    "properties": { "params": { "$ref": "#/components/schemas/ActionParams" } }
                },
                "ActionBatch": {
                    "type": "object",
                    "required": ["items"],
                    "properties": {
                        "items": {
                            "type": "array",
                            "items": { "$ref": "#/components/schemas/ActionItem" }
                        }
                    }
                },
                "FilterDto": {
                    "type": "object",
                    "properties": { "tag": { "type": "string" } }
                },
                "SearchQueryDto": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string" },
                        "limit": { "type": "integer", "format": "int64", "default": 50 }
                    }
                }
            }
        }
    })
}

fn check_generated_item_derives(item: &syn::Item) -> Option<&'static str> {
    match item {
        syn::Item::Enum(e) if e.ident == "ReactionType" => {
            assert!(
                e.variants.iter().any(|v| v.ident == "Unknown"),
                "ReactionType must contain Unknown(String) variant"
            );
            assert_derives(
                "ReactionType",
                &item_derive_names(&e.attrs),
                &["Clone", "Debug", "Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                &["Copy"],
            );
            Some("ReactionType")
        }
        syn::Item::Struct(s) if s.ident == "ReactionHolder" => {
            assert_derives(
                "ReactionHolder",
                &item_derive_names(&s.attrs),
                &["Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                &["Copy"],
            );
            Some("ReactionHolder")
        }
        syn::Item::Struct(s) if s.ident == "CropParams" => {
            assert_derives(
                "CropParams",
                &item_derive_names(&s.attrs),
                &["Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                &["Copy"],
            );
            Some("CropParams")
        }
        syn::Item::Struct(s) if s.ident == "RotateParams" => {
            assert_derives(
                "RotateParams",
                &item_derive_names(&s.attrs),
                &["Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                &["Copy"],
            );
            Some("RotateParams")
        }
        syn::Item::Enum(e) if e.ident == "ActionParams" => {
            assert!(
                e.variants.iter().any(|v| v.ident == "Unknown"),
                "ActionParams must contain Unknown(Value) variant"
            );
            assert_derives(
                "ActionParams",
                &item_derive_names(&e.attrs),
                &["Eq", "PartialEq"],
                &["Copy", "Hash", "Ord", "PartialOrd"],
            );
            Some("ActionParams")
        }
        syn::Item::Struct(s) if s.ident == "ActionItem" => {
            assert_derives(
                "ActionItem",
                &item_derive_names(&s.attrs),
                &["Eq", "PartialEq"],
                &["Copy", "Hash", "Ord", "PartialOrd"],
            );
            Some("ActionItem")
        }
        syn::Item::Struct(s) if s.ident == "ActionBatch" => {
            assert_derives(
                "ActionBatch",
                &item_derive_names(&s.attrs),
                &["Eq", "PartialEq"],
                &["Copy", "Hash", "Ord", "PartialOrd"],
            );
            Some("ActionBatch")
        }
        syn::Item::Struct(s) if s.ident == "FilterDTO" => {
            assert_derives("FilterDTO", &item_derive_names(&s.attrs), &["Default"], &["Copy"]);
            Some("FilterDTO")
        }
        _ => None,
    }
}

#[test]
fn codegen_typify_pipeline_preserves_valid_derives_and_defaults() {
    let file = xtask::models::build_models_ast(&sample_typify_pipeline_spec()).expect("build_models_ast must succeed");
    let rendered = prettyplease::unparse(&file);

    assert!(
        !rendered.contains("::std::default::Default::default()"),
        "expected Default::default() paths to be normalized:\n{rendered}"
    );
    assert!(
        rendered.contains("impl Default for SearchQueryDTO"),
        "expected SearchQueryDTO to implement Default:\n{rendered}"
    );
    assert!(
        rendered.contains("query: None"),
        "expected SearchQueryDTO::default() to initialize query with None:\n{rendered}"
    );

    let mut verified: Vec<&'static str> = file.items.iter().filter_map(check_generated_item_derives).collect();
    verified.sort_unstable();
    pretty_assertions::assert_eq!(
        verified,
        vec![
            "ActionBatch",
            "ActionItem",
            "ActionParams",
            "CropParams",
            "FilterDTO",
            "ReactionHolder",
            "ReactionType",
            "RotateParams",
        ]
    );
}

#[test]
fn transform_forward_compatible_enums_strips_copy_and_type_aliases_transitively() {
    let mut file: syn::File = syn::parse_quote! {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub enum UnitKind {
            #[serde(rename = "alpha")]
            Alpha,
        }

        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct KindHolder(pub UnitKind);

        pub type KindAlias = KindHolder;

        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub enum KindEnvelope {
            Wrapped(KindAlias),
        }

        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        #[serde(rename_all = "camelCase", untagged)]
        pub enum UntaggedUnion {
            Int(i64),
        }

        pub type UnionAlias = UntaggedUnion;

        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct UnionHolder {
            pub union_val: Option<UnionAlias>,
        }
    };

    transform_forward_compatible_enums(&mut file);

    for item in &file.items {
        match item {
            syn::Item::Struct(s) if s.ident == "KindHolder" => {
                assert_derives(
                    "KindHolder",
                    &item_derive_names(&s.attrs),
                    &["Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                    &["Copy"],
                );
            }
            syn::Item::Enum(e) if e.ident == "KindEnvelope" => {
                assert_derives(
                    "KindEnvelope",
                    &item_derive_names(&e.attrs),
                    &["Eq", "Hash", "Ord", "PartialEq", "PartialOrd"],
                    &["Copy"],
                );
            }
            syn::Item::Enum(e) if e.ident == "UntaggedUnion" => {
                assert!(
                    e.variants.iter().any(|v| v.ident == "Unknown"),
                    "UntaggedUnion with combined serde attrs must get Unknown(Value)"
                );
                assert_derives(
                    "UntaggedUnion",
                    &item_derive_names(&e.attrs),
                    &["Eq", "PartialEq"],
                    &["Copy", "Hash", "Ord", "PartialOrd"],
                );
            }
            syn::Item::Struct(s) if s.ident == "UnionHolder" => {
                assert_derives(
                    "UnionHolder",
                    &item_derive_names(&s.attrs),
                    &["Eq", "PartialEq"],
                    &["Copy", "Hash", "Ord", "PartialOrd"],
                );
            }
            _ => {}
        }
    }
}
