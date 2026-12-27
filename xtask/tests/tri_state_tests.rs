mod common;

use std::collections::BTreeSet;

use common::real_spec;
use pretty_assertions::assert_eq;
use quote::ToTokens;
use serde_json::{Value, json};
use xtask::common::naming::rename_type;
use xtask::common::spec::{base_type, is_nullable};
use xtask::models::ast::{extract_option_inner, get_wire_field_name};
use xtask::models::build_models_ast;
use xtask::models::usage::SchemaUsage;

fn sample_spec(edit_properties: &Value) -> Value {
    let content = |schema: &str| {
        let schema_ref = format!("#/components/schemas/{schema}");
        json!({ "content": { "application/json": { "schema": { "$ref": schema_ref } } } })
    };
    json!({
        "openapi": "3.1.0",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": {
            "/items": { "patch": { "requestBody": content("EditDto"), "responses": { "200": content("ItemDto") } } }
        },
        "components": {
            "schemas": {
                "EditDto": { "type": "object", "required": ["owner"], "properties": edit_properties },
                "ItemDto": { "type": "object", "properties": { "name": { "type": ["string", "null"] } } }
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
            if usage.is_request(schema_name) && is_nullable(prop_schema) && !required.contains(&json!(prop)) {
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
        "owner": { "type": ["string", "null"] },
        "title": { "type": "string" },
        "coverId": { "type": ["string", "null"] }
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
    let file = build_models_ast(&sample_spec(&json!({ "type": { "type": ["string", "null"] } })))
        .expect("build_models_ast must succeed");
    let rendered = prettyplease::unparse(&file);

    assert!(rendered.contains("pub fn type_null(mut self) -> Self"), "{rendered}");
}

#[test]
#[should_panic(expected = "EditDTO already has a field named `slug_null`")]
fn generation_stops_when_a_null_setter_would_collide_with_a_field() {
    let _ = build_models_ast(&sample_spec(&json!({
        "slug": { "type": ["string", "null"] },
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
            if base_type(prop_schema) != Some("array") {
                continue;
            }
            let field = (rename_type(schema_name), prop.clone());
            arrays.insert(field.clone());
            if is_nullable(prop_schema) {
                nullable_arrays.insert(field);
            } else if usage.is_update(schema_name) && !required.contains(&json!(prop)) {
                expected.insert(field);
            }
        }
    }

    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let generated: BTreeSet<(String, String)> = struct_fields(&file)
        .filter(|(_, _, ty)| {
            extract_option_inner(ty).is_some_and(|inner| {
                let inner = inner.to_token_stream().to_string();
                inner.trim_start_matches("Redact < ").starts_with("Vec")
            })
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

/// Lists the properties below `node` that the null and empty-list rules do not reach: these rules only read
/// the top-level `properties` of a schema. References are not followed, each schema is checked on its own.
fn collect_unreached_properties(node: &Value, path: &str, is_update: bool, unreached: &mut Vec<String>) {
    let is_top_level = !path.contains('/');
    match node {
        Value::Object(map) => {
            for (key, child) in map {
                let path = format!("{path}/{key}");
                let Some(properties) = child.as_object().filter(|_| key == "properties") else {
                    collect_unreached_properties(child, &path, is_update, unreached);
                    continue;
                };
                let required = map.get("required").and_then(Value::as_array);
                for (name, schema) in properties {
                    let path = format!("{path}/{name}");
                    let is_required = required.is_some_and(|names| names.contains(&json!(name)));
                    let is_optional_list = is_update && base_type(schema) == Some("array") && !is_required;
                    if !is_top_level && (is_nullable(schema) || is_optional_list) {
                        unreached.push(path.clone());
                    }
                    collect_unreached_properties(schema, &path, is_update, unreached);
                }
            }
        }
        Value::Array(items) => {
            for (index, item) in items.iter().enumerate() {
                collect_unreached_properties(item, &format!("{path}/{index}"), is_update, unreached);
            }
        }
        _ => {}
    }
}

fn unreached_request_properties(spec: &Value) -> Vec<String> {
    let usage = SchemaUsage::from_spec(spec);
    let mut unreached = Vec::new();
    for (name, schema) in spec["components"]["schemas"].as_object().expect("schemas") {
        if usage.is_request(name) {
            collect_unreached_properties(schema, name, usage.is_update(name), &mut unreached);
        }
    }
    unreached
}

#[test]
fn request_properties_of_the_spec_are_all_reached_by_the_null_and_empty_list_rules() {
    let unreached = unreached_request_properties(&real_spec());
    assert!(
        unreached.is_empty(),
        "the generator would silently drop `null` or an empty list for these properties, because it only reads the \
         top-level `properties` of a request schema (xtask/src/models/ast.rs, transform_tri_state_fields and \
         transform_optional_update_lists): {unreached:#?}"
    );
}

#[test]
fn unreached_properties_are_reported_in_all_of_parts_and_inline_objects() {
    let list = json!({ "type": "array", "items": { "type": "string" } });
    let nested = json!({
        "type": "object",
        "required": ["ids"],
        "properties": { "color": { "type": ["string", "null"] }, "ids": list, "tags": list }
    });
    let mut spec = sample_spec(&json!({
        "owner": { "type": "string" },
        "title": { "type": ["string", "null"] },
        "names": list,
        "style": nested
    }));
    let schemas = &mut spec["components"]["schemas"];
    schemas["ComposedDto"] = json!({ "allOf": [{ "$ref": "#/components/schemas/EditDto" }, nested] });
    schemas["ItemDto"]["properties"]["style"] = nested;
    let body =
        json!({ "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ComposedDto" } } } });
    spec["paths"]["/composed"] = json!({ "post": { "requestBody": body, "responses": {} } });

    assert_eq!(
        unreached_request_properties(&spec),
        [
            "ComposedDto/allOf/1/properties/color",
            "EditDto/properties/style/properties/color",
            "EditDto/properties/style/properties/tags",
        ]
    );
}

#[test]
fn update_array_becomes_option_vec_and_nullable_array_stays_tri_state() {
    let file = build_models_ast(&sample_spec(&json!({
        "owner": { "type": "array", "items": { "type": "string" } },
        "tags": { "type": "array", "items": { "type": "string" } },
        "ids": { "type": ["array", "null"], "items": { "type": "string" } }
    })))
    .expect("build_models_ast must succeed");

    assert_eq!(field_type(&file, "EditDTO", "owner"), "Vec<String>");
    assert_eq!(field_type(&file, "EditDTO", "tags"), "Option<Vec<String>>");
    assert_eq!(field_type(&file, "EditDTO", "ids"), "Option<Option<Vec<String>>>");
    let rendered = prettyplease::unparse(&file);
    let (_, null_setter) = rendered
        .split_once("pub fn ids_null(mut self) -> Self {")
        .expect("a null setter");
    assert!(
        null_setter.trim_start().starts_with("self.ids = Some(None);"),
        "{rendered}"
    );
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
