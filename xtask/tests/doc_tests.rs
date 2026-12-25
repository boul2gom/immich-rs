use std::path::Path;

use pretty_assertions::assert_eq;
use serde_json::Value;
use xtask::common::doc::sanitize_doc_line;
use xtask::models::build_models_ast;

fn real_spec() -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../open-api/immich-openapi-specs.json");
    let raw = std::fs::read_to_string(path).expect("the OpenAPI spec must be readable");
    serde_json::from_str(&raw).expect("the OpenAPI spec must be valid JSON")
}

/// Text of the "Type" cell of a struct's doc table, without the link target: `` [`Vec<Foo>`](crate::Foo) `` -> `Vec<Foo>`.
fn doc_type(file: &syn::File, struct_name: &str, field: &str) -> String {
    let item = file
        .items
        .iter()
        .find_map(|item| match item {
            syn::Item::Struct(s) if s.ident == struct_name => Some(s),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{struct_name} must be generated"));
    let prefix = format!("| `{field}` | ");
    let row = item
        .attrs
        .iter()
        .filter_map(|attr| match &attr.meta {
            syn::Meta::NameValue(nv) => match &nv.value {
                syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(s), ..
                }) => Some(s.value()),
                _ => None,
            },
            _ => None,
        })
        .find_map(|line| line.trim_start().strip_prefix(&prefix).map(str::to_owned))
        .unwrap_or_else(|| panic!("{struct_name} has no doc row for {field}"));
    let cell = row.split(" | ").next().expect("a type cell");
    let start = cell.find('`').expect("a backticked type") + 1;
    let end = start + cell[start..].find('`').expect("a closing backtick");
    cell[start..end].to_owned()
}

#[test]
fn doc_table_shows_the_real_field_type_without_option_layers() {
    let file = build_models_ast(&real_spec()).expect("build_models_ast must succeed");

    for (struct_name, field, expected) in [
        ("SearchFilter", "album_ids", "IdsFilter"),
        ("PersonUpdateDTO", "birth_date", "NaiveDate"),
        ("AssetResponseDTO", "live_photo_video_id", "String"),
        ("MetadataSearchDTO", "page", "NonZeroU64"),
        ("MetadataSearchDTO", "album_ids", "Vec<AlbumId>"),
    ] {
        assert_eq!(doc_type(&file, struct_name, field), expected, "{struct_name}.{field}");
    }
}

#[test]
fn sanitize_doc_line_keeps_non_ascii_after_a_backslash() {
    assert_eq!(sanitize_doc_line("a \\é b"), "a \\é b");
}
