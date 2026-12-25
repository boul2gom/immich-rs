mod common;

use std::collections::{BTreeMap, HashMap};

use common::real_spec;
use pretty_assertions::assert_eq;
use quote::ToTokens;
use serde_json::{Value, json};
use xtask::common::naming::rename_type;
use xtask::common::secrets::is_secret_field;
use xtask::models::ast::{extract_option_inner, get_wire_field_name};
use xtask::models::build_models_ast;

const SECRET_WORDS: [&str; 7] = [
    "password",
    "secret",
    "token",
    "pincode",
    "licensekey",
    "activationkey",
    "codeverifier",
];

/// Properties named like a secret that do not hold one, such as the objects describing how to log in.
const VISIBLE_PROPERTIES: [&str; 2] = ["passwordLogin", "tokenEndpointAuthMethod"];

fn spec_with_schemas(schemas: &Value) -> Value {
    json!({
        "openapi": "3.1.0",
        "info": { "title": "Test", "version": "1.0.0" },
        "paths": {},
        "components": { "schemas": schemas }
    })
}

fn looks_secret(property: &str) -> bool {
    let property = property.to_lowercase();
    SECRET_WORDS.iter().any(|word| property.contains(word))
}

/// `Struct.wire_name` or `Enum::Variant.wire_name` of every named field, with its type and whether the generated
/// `Debug` redacts it. Enums keep their derived `Debug`, so their fields never are.
fn generated_fields(file: &syn::File) -> HashMap<String, (syn::Type, bool)> {
    let debug_impls: HashMap<String, String> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(i) => Some(i),
            _ => None,
        })
        .filter(|i| {
            i.trait_
                .as_ref()
                .is_some_and(|(path, _)| path.segments.last().is_some_and(|s| s.ident == "Debug"))
        })
        .map(|i| {
            let code = i.to_token_stream().to_string().replace(' ', "");
            (i.self_ty.to_token_stream().to_string(), code)
        })
        .collect();

    let mut fields = HashMap::new();
    for item in &file.items {
        match item {
            syn::Item::Struct(s) => {
                for field in s.fields.iter().filter(|f| f.ident.is_some()) {
                    let name = format!("\"{}\",", field.ident.to_token_stream());
                    let redacted = debug_impls.get(&s.ident.to_string()).is_some_and(|code| {
                        code.split(".field(")
                            .any(|call| call.starts_with(&name) && call.contains("[REDACTED]"))
                    });
                    let key = format!("{}.{}", s.ident, get_wire_field_name(field));
                    fields.insert(key, (field.ty.clone(), redacted));
                }
            }
            syn::Item::Enum(e) => {
                for variant in &e.variants {
                    for field in variant.fields.iter().filter(|f| f.ident.is_some()) {
                        let key = format!("{}::{}.{}", e.ident, variant.ident, get_wire_field_name(field));
                        fields.insert(key, (field.ty.clone(), false));
                    }
                }
            }
            _ => {}
        }
    }
    fields
}

/// `Schema.property` of every field that looks like a secret, and whether the generated `Debug` redacts it.
/// Booleans and `VISIBLE_PROPERTIES` hold no secret whatever their name.
fn secret_looking_fields(spec: &Value) -> BTreeMap<String, bool> {
    let schemas = spec["components"]["schemas"].as_object().expect("schemas");
    generated_fields(&build_models_ast(spec).expect("build_models_ast must succeed"))
        .into_iter()
        .filter_map(|(field, (ty, redacted))| {
            let (owner, property) = field.split_once('.').expect("owner.property");
            let mut ty = &ty;
            while let Some(inner) = extract_option_inner(ty) {
                ty = inner;
            }
            let is_bool = ty.to_token_stream().to_string() == "bool";
            if !looks_secret(property) || is_bool || VISIBLE_PROPERTIES.contains(&property) {
                return None;
            }
            let (type_name, variant) = owner.split_at(owner.find("::").unwrap_or(owner.len()));
            let schema = schemas.keys().find(|name| rename_type(name) == type_name);
            let schema = schema.map_or(type_name, String::as_str);
            Some((format!("{schema}{variant}.{property}"), redacted))
        })
        .collect()
}

#[test]
fn secret_looking_fields_of_the_spec_are_redacted() {
    let fields = secret_looking_fields(&real_spec());
    assert!(!fields.is_empty());
    for (field, redacted) in fields {
        assert!(
            redacted,
            "new secret-looking field {field}: if it holds a secret, add it to xtask/src/common/secrets.rs \
             (if it is listed already, transform_redact_debug does not support its type); \
             if it does not (a date, a count), add its name to VISIBLE_PROPERTIES in this file"
        );
    }
}

#[test]
fn guard_flags_secrets_of_one_of_objects() {
    let spec = spec_with_schemas(&json!({ "EvDto": { "oneOf": [
        {
            "type": "object",
            "required": ["kind", "password", "apiToken"],
            "properties": {
                "kind": { "type": "string", "enum": ["x"] },
                "password": { "type": "string" },
                "apiToken": { "type": "string" }
            }
        },
        {
            "type": "object",
            "required": ["kind", "name"],
            "properties": { "kind": { "type": "string", "enum": ["y"] }, "name": { "type": "string" } }
        }
    ] } }));

    assert_eq!(
        secret_looking_fields(&spec),
        BTreeMap::from([
            ("EvDto::X.apiToken".to_string(), false),
            ("EvDto::X.password".to_string(), false)
        ])
    );
}

#[test]
fn guard_flags_secrets_that_are_not_plain_strings() {
    let spec = spec_with_schemas(&json!({
        "Tok": { "type": "object", "properties": { "value": { "type": "string" } } },
        "BotDto": { "type": "object", "properties": {
            "apiTokens": { "type": "array", "items": { "type": "string" } },
            "token": { "$ref": "#/components/schemas/Tok" },
            "hasPassword": { "type": "boolean" },
            "resetPassword": { "type": ["boolean", "null"] }
        } }
    }));

    assert_eq!(
        secret_looking_fields(&spec),
        BTreeMap::from([
            ("BotDto.apiTokens".to_string(), false),
            ("BotDto.token".to_string(), false)
        ])
    );
}

#[test]
fn generic_property_names_are_redacted_only_in_the_listed_schemas() {
    let generated = generated_fields(&build_models_ast(&real_spec()).expect("build_models_ast must succeed"));
    for (schema, property, secret) in [
        ("SharedLinkResponseDto", "key", true),
        ("OAuthCallbackDto", "url", true),
        ("OAuthCallbackDto", "state", true),
        ("OAuthConfigDto", "state", true),
        ("OAuthAuthorizeResponseDto", "url", true),
        ("SharedLinkCreateDto", "slug", true),
        ("SharedLinkEditDto", "slug", true),
        ("SharedLinkResponseDto", "slug", true),
        ("SyncUserMetadataV1", "value", true),
        ("QueueJobResponseDto", "data", true),
        ("AuthCodeResponseDto", "code", true),
        ("AuthCodeExchangeDto", "code", true),
        ("AuthCodeExchangeDto", "codeVerifier", true),
        ("AppriseNotificationsResponse", "urls", true),
        ("AppriseNotificationsUpdate", "urls", true),
        ("AdminConfigAppriseDto", "password", true),
        ("AdminConfigAppriseDto", "configId", true),
        ("AdminConfigFieldDto", "value", true),
        ("AdminConfigFieldSourceDto", "value", true),
        ("AdminConfigFieldDto", "key", false),
        ("ValidationIssueDto", "code", false),
        ("AssetMetadataResponseDto", "key", false),
        ("AssetMetadataResponseDto", "value", false),
        ("MapMarkerResponseDto", "state", false),
    ] {
        assert_eq!(is_secret_field(schema, property), secret, "{schema}.{property}");
        let (_, redacted) = &generated[&format!("{}.{property}", rename_type(schema))];
        assert_eq!(*redacted, secret, "generated Debug of {schema}.{property}");
    }
}

#[test]
fn metadata_value_is_redacted_in_every_user_metadata_version_only() {
    let metadata = json!({ "type": "object", "required": ["value"], "properties": {
        "value": { "type": "object", "additionalProperties": {} }
    } });
    let spec = spec_with_schemas(&json!({ "SyncUserMetadataV2": metadata, "SyncAssetMetadataV1": metadata }));
    let generated = generated_fields(&build_models_ast(&spec).expect("build_models_ast must succeed"));

    assert!(generated["SyncUserMetadataV2.value"].1);
    assert!(!generated["SyncAssetMetadataV1.value"].1);
}

#[test]
fn booleans_named_like_a_secret_stay_visible() {
    let generated = generated_fields(&build_models_ast(&real_spec()).expect("build_models_ast must succeed"));
    let (_, redacted) = &generated["AuthStatusResponseDTO.password"];
    assert!(!redacted);
}

#[test]
fn secret_of_an_inline_object_is_redacted() {
    let spec = spec_with_schemas(&json!({ "OuterDto": { "type": "object", "properties": { "login": {
        "type": "object", "properties": { "password": { "type": "string" }, "name": { "type": "string" } }
    } } } }));
    let generated = generated_fields(&build_models_ast(&spec).expect("build_models_ast must succeed"));

    assert!(generated["OuterLogin.password"].1);
    assert!(!generated["OuterLogin.name"].1);
}

#[test]
fn nullable_secret_object_keeps_its_option_layer() {
    let spec = spec_with_schemas(
        &json!({ "VaultDto": { "type": "object", "required": ["secret"], "properties": {
        "secret": { "type": ["object", "null"], "additionalProperties": {} }
    } } }),
    );
    let file = build_models_ast(&spec).expect("build_models_ast must succeed");
    let code = file.to_token_stream().to_string().replace(' ', "");

    assert!(
        code.contains(r#".field("secret",&self.secret.as_ref().map(|_|"[REDACTED]"))"#),
        "{code}"
    );
}
