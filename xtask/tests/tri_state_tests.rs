use std::collections::BTreeSet;
use std::path::Path;

use pretty_assertions::assert_eq;
use quote::ToTokens;
use serde_json::{Value, json};
use xtask::common::naming::rename_type;
use xtask::models::ast::{extract_option_inner, get_wire_field_name};
use xtask::models::build_models_ast;
use xtask::models::usage::SchemaUsage;

fn real_spec() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-api/immich-openapi-specs.json");
    let raw = std::fs::read_to_string(path).expect("the OpenAPI spec must be readable");
    serde_json::from_str(&raw).expect("the OpenAPI spec must be valid JSON")
}

fn sample_spec(edit_properties: &Value) -> Value {
    let content = |schema: &str| {
        let schema_ref = format!("#/components/schemas/{schema}");
        json!({ "content": { "application/json": { "schema": { "$ref": schema_ref } } } })
    };
    json!({
        "openapi": "3.0.0",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": {
            "/items": { "patch": { "requestBody": content("EditDto"), "responses": { "200": content("ItemDto") } } }
        },
        "components": {
            "schemas": {
                "EditDto": { "type": "object", "required": ["owner"], "properties": edit_properties },
                "ItemDto": { "type": "object", "properties": { "name": { "type": "string", "nullable": true } } }
            }
        }
    })
}

/// `(struct, wire field name, type)` of every named field.
fn struct_fields(file: &syn::File) -> impl Iterator<Item = (String, String, &syn::Type)> {
    file.items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Struct(s) => Some(s),
            _ => None,
        })
        .flat_map(|s| {
            s.fields
                .iter()
                .filter(|f| f.ident.is_some())
                .map(|f| (s.ident.to_string(), get_wire_field_name(f), &f.ty))
        })
}

fn field_type(file: &syn::File, struct_name: &str, wire_name: &str) -> String {
    struct_fields(file)
        .find(|(name, wire, _)| name == struct_name && wire == wire_name)
        .map_or_else(
            || panic!("{struct_name}.{wire_name} must be generated"),
            |(_, _, ty)| ty.to_token_stream().to_string().replace(' ', ""),
        )
}

#[test]
fn tri_state_fields_are_exactly_the_optional_nullable_request_properties() {
    let spec = real_spec();
    let usage = SchemaUsage::from_spec(&spec);
    let mut expected = BTreeSet::new();
    for (schema_name, schema) in spec["components"]["schemas"].as_object().expect("schemas") {
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        for (prop, prop_schema) in schema["properties"].as_object().into_iter().flatten() {
            if usage.is_request(schema_name) && prop_schema["nullable"] == true && !required.contains(&json!(prop)) {
                expected.insert((rename_type(schema_name), prop.clone()));
            }
        }
    }

    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let generated: BTreeSet<(String, String)> = struct_fields(&file)
        .filter(|(_, _, ty)| extract_option_inner(ty).and_then(extract_option_inner).is_some())
        .map(|(name, wire, _)| (name, wire))
        .collect();

    assert!(!expected.is_empty());
    assert_eq!(generated, expected);
    assert_eq!(field_type(&file, "ExifResponseDTO", "city"), "Option<String>");
}

#[test]
fn required_non_nullable_and_response_fields_keep_their_type() {
    let file = build_models_ast(&sample_spec(&json!({
        "owner": { "type": "string", "nullable": true },
        "title": { "type": "string" },
        "coverId": { "type": "string", "nullable": true }
    })))
    .expect("build_models_ast must succeed");

    assert_eq!(field_type(&file, "EditDTO", "coverId"), "Option<Option<String>>");
    for (struct_name, wire_name) in [("EditDTO", "owner"), ("EditDTO", "title"), ("ItemDTO", "name")] {
        assert_eq!(
            field_type(&file, struct_name, wire_name),
            "Option<String>",
            "{struct_name}.{wire_name}"
        );
    }
}

#[test]
fn null_setter_of_a_keyword_field_has_no_double_underscore() {
    let file = build_models_ast(&sample_spec(&json!({ "type": { "type": "string", "nullable": true } })))
        .expect("build_models_ast must succeed");
    let rendered = prettyplease::unparse(&file);

    assert!(rendered.contains("pub fn type_null(mut self) -> Self"), "{rendered}");
}

#[test]
#[should_panic(expected = "EditDTO already has a field named `slug_null`")]
fn generation_stops_when_a_null_setter_would_collide_with_a_field() {
    let _ = build_models_ast(&sample_spec(&json!({
        "slug": { "type": "string", "nullable": true },
        "slugNull": { "type": "boolean" }
    })));
}

#[test]
fn optional_non_nullable_arrays_of_update_schemas_are_option_vec() {
    let spec = real_spec();
    let usage = SchemaUsage::from_spec(&spec);
    let mut expected = BTreeSet::new();
    let mut arrays = BTreeSet::new();
    let mut nullable_arrays = BTreeSet::new();
    for (schema_name, schema) in spec["components"]["schemas"].as_object().expect("schemas") {
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        for (prop, prop_schema) in schema["properties"].as_object().into_iter().flatten() {
            if prop_schema["type"] != "array" {
                continue;
            }
            let field = (rename_type(schema_name), prop.clone());
            arrays.insert(field.clone());
            if prop_schema["nullable"] == true {
                nullable_arrays.insert(field);
            } else if usage.is_update(schema_name) && !required.contains(&json!(prop)) {
                expected.insert(field);
            }
        }
    }

    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let generated: BTreeSet<(String, String)> = struct_fields(&file)
        .filter(|(_, _, ty)| {
            extract_option_inner(ty).is_some_and(|inner| inner.to_token_stream().to_string().starts_with("Vec"))
        })
        .map(|(name, wire, _)| (name, wire))
        .collect();

    assert!(expected.contains(&("UpdateLibraryDTO".to_string(), "exclusionPatterns".to_string())));
    assert_eq!(
        expected.difference(&generated).collect::<Vec<_>>(),
        Vec::<&(String, String)>::new()
    );
    // Any other array turned into `Option<Vec<_>>` must be nullable, never a converted required one
    // (binary strings are `Vec<u8>` too, but are not arrays in the spec).
    let over_converted: Vec<_> = generated
        .difference(&expected)
        .filter(|field| arrays.contains(*field) && !nullable_arrays.contains(*field))
        .collect();
    assert_eq!(
        over_converted,
        Vec::<&(String, String)>::new(),
        "converted although required"
    );
    assert_eq!(
        field_type(&file, "UpdateLibraryDTO", "exclusionPatterns"),
        "Option<Vec<String>>"
    );
    assert_eq!(
        field_type(&file, "CreateLibraryDTO", "exclusionPatterns"),
        "Vec<String>"
    );
}

#[test]
fn update_array_becomes_option_vec_and_nullable_array_stays_tri_state() {
    let file = build_models_ast(&sample_spec(&json!({
        "owner": { "type": "array", "items": { "type": "string" } },
        "tags": { "type": "array", "items": { "type": "string" } },
        "ids": { "type": "array", "items": { "type": "string" }, "nullable": true }
    })))
    .expect("build_models_ast must succeed");

    assert_eq!(field_type(&file, "EditDTO", "owner"), "Vec<String>");
    assert_eq!(field_type(&file, "EditDTO", "tags"), "Option<Vec<String>>");
    assert_eq!(field_type(&file, "EditDTO", "ids"), "Option<Option<Vec<String>>>");
}

#[test]
fn array_of_a_create_only_schema_stays_a_plain_vec() {
    let mut spec = sample_spec(&json!({ "tags": { "type": "array", "items": { "type": "string" } } }));
    spec["paths"]["/items"] = json!({
        "post": spec["paths"]["/items"]["patch"].clone()
    });
    let file = build_models_ast(&spec).expect("build_models_ast must succeed");

    assert_eq!(field_type(&file, "EditDTO", "tags"), "Vec<String>");
}
