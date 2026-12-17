use std::path::Path;

use xtask::common::naming::{rename_type, to_snake_case};
use xtask::common::secrets::{SECRET_FIELDS, is_reviewed_non_secret, is_secret_field, looks_like_secret};
use xtask::models::ast::transform_redact_secrets;

/// Builds a file with one struct per `SECRET_FIELDS` entry. Fields alternate between `String` and
/// `Option<String>` so both shapes are exercised.
fn synthetic_models() -> syn::File {
    let mut items: Vec<syn::Item> = Vec::new();
    for (struct_name, fields) in SECRET_FIELDS {
        let struct_ident = quote::format_ident!("{struct_name}");
        let field_tokens = fields.iter().enumerate().map(|(i, field)| {
            let field_ident = quote::format_ident!("{field}");
            if i % 2 == 0 {
                quote::quote! { pub #field_ident: String }
            } else {
                quote::quote! { pub #field_ident: Option<String> }
            }
        });
        items.push(syn::parse_quote! {
            pub struct #struct_ident {
                pub public_value: String,
                #(#field_tokens),*
            }
        });
    }
    syn::File {
        shebang: None,
        frontmatter: None,
        attrs: vec![],
        items,
    }
}

#[test]
fn redact_transform_wraps_every_listed_secret_field_and_nothing_else() {
    let mut file = synthetic_models();
    let missing = transform_redact_secrets(&mut file).expect("every listed field is a String");
    assert!(missing.is_empty(), "every listed field exists: {missing:?}");

    let rendered = prettyplease::unparse(&file);

    // Every listed field is wrapped exactly once ...
    let total_fields: usize = SECRET_FIELDS.iter().map(|(_, fields)| fields.len()).sum();
    let wrapped = rendered.matches("Redact<String>").count();
    assert_eq!(
        wrapped, total_fields,
        "one `Redact<String>` per listed field:\n{rendered}"
    );

    // ... and no plain `String` or `Option<String>` is left among the secrets (every `<String>` sits in a `Redact`).
    assert_eq!(
        rendered.matches("<String>").count(),
        wrapped,
        "a listed secret field is still a plain `String`:\n{rendered}"
    );

    // Non-secret fields stay untouched (one `public_value: String` per struct, and only those remain plain).
    assert_eq!(
        rendered.matches(": String").count(),
        SECRET_FIELDS.len(),
        "non-secret fields must stay plain `String`:\n{rendered}"
    );
}

#[test]
fn redact_transform_reports_listed_fields_missing_from_a_partial_spec() {
    let mut file: syn::File = syn::parse_quote! {
        pub struct LoginCredentialDTO {
            pub email: String,
            pub password: String,
        }
    };
    let missing = transform_redact_secrets(&mut file).expect("a partial spec is not an error");

    assert!(
        !missing.contains(&"LoginCredentialDTO.password".to_string()),
        "{missing:?}"
    );
    assert!(missing.contains(&"UserUpdateMeDTO.password".to_string()), "{missing:?}");
    assert!(
        prettyplease::unparse(&file).contains("pub password: Redact<String>"),
        "fields that exist are still wrapped"
    );
}

#[test]
fn redact_transform_fails_when_a_listed_field_is_not_a_string() {
    let mut file = synthetic_models();
    let broken: syn::Item = syn::parse_quote! {
        pub struct LoginCredentialDTO {
            pub password: u32,
        }
    };
    let slot = file
        .items
        .iter_mut()
        .find(|item| matches!(item, syn::Item::Struct(s) if s.ident == "LoginCredentialDTO"))
        .expect("LoginCredentialDTO is in the secret list");
    *slot = broken;

    let err = transform_redact_secrets(&mut file).expect_err("`password: u32` is not a String");
    assert!(err.to_string().contains("LoginCredentialDTO.password"), "{err}");
}

/// Fails when a (newer) Immich `OpenAPI` specification contains a string field whose name looks like a secret
/// but which is neither redacted (`SECRET_FIELDS`) nor reviewed as harmless (`REVIEWED_NON_SECRETS`).
#[test]
fn spec_has_no_unreviewed_secret_looking_string_fields() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (spec, _) = xtask::common::spec::load_openapi_spec(&workspace_root).expect("local spec loads");

    let schemas = spec["components"]["schemas"].as_object().expect("schemas object");
    let mut unreviewed: Vec<String> = Vec::new();

    for (schema_name, schema) in schemas {
        let Some(properties) = schema.get("properties").and_then(|p| p.as_object()) else {
            continue;
        };
        let struct_name = rename_type(schema_name);
        for (property, definition) in properties {
            let is_string = definition["type"] == "string"
                || (definition["type"] == "array" && definition["items"]["type"] == "string");
            if !is_string {
                continue;
            }
            let field_snake = to_snake_case(property);
            if looks_like_secret(&field_snake)
                && !is_secret_field(&struct_name, &field_snake)
                && !is_reviewed_non_secret(&struct_name, &field_snake)
            {
                unreviewed.push(format!("{struct_name}.{field_snake}"));
            }
        }
    }

    unreviewed.sort();
    assert!(
        unreviewed.is_empty(),
        "secret-looking fields are not covered: {unreviewed:?}.\n\
         Add them to `SECRET_FIELDS` (redact) or `REVIEWED_NON_SECRETS` (harmless) in `xtask/src/common/secrets.rs`."
    );
}

#[test]
fn generated_models_wrap_secret_fields_in_redact() {
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let (spec, _) = xtask::common::spec::load_openapi_spec(&workspace_root).expect("local spec loads");

    let file = xtask::models::build_models_ast(&spec).expect("generation succeeds with the current secret list");

    // Non-secret fields next to a secret stay plain `String`.
    let login = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == "LoginCredentialDTO" => Some(s),
            _ => None,
        })
        .expect("LoginCredentialDTO is generated");
    let syn::Fields::Named(login_fields) = &login.fields else {
        panic!("LoginCredentialDTO has named fields");
    };
    let email = login_fields
        .named
        .iter()
        .find(|f| f.ident.as_ref().is_some_and(|i| i == "email"))
        .expect("email field");
    assert_eq!(quote::ToTokens::to_token_stream(&email.ty).to_string(), "String");

    // Every list entry must exist in the real specification and be wrapped; otherwise the list is stale.
    let mut not_wrapped: Vec<String> = Vec::new();
    for (struct_name, fields) in SECRET_FIELDS {
        for field_snake in *fields {
            let wrapped = file.items.iter().any(|item| {
                let syn::Item::Struct(s) = item else {
                    return false;
                };
                let syn::Fields::Named(named) = &s.fields else {
                    return false;
                };
                s.ident == struct_name
                    && named.named.iter().any(|f| {
                        to_snake_case(&xtask::models::ast::get_wire_field_name(f)) == *field_snake
                            && quote::ToTokens::to_token_stream(&f.ty).to_string().contains("Redact")
                    })
            });
            if !wrapped {
                not_wrapped.push(format!("{struct_name}.{field_snake}"));
            }
        }
    }
    assert!(
        not_wrapped.is_empty(),
        "listed secret fields missing from the real spec or not wrapped: {not_wrapped:?}\n\
         Update `xtask/src/common/secrets.rs`."
    );
}
