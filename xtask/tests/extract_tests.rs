mod common;

use common::real_spec;
use pretty_assertions::assert_eq;
use serde_json::{Value, json};
use xtask::client::detect_pagination::PaginationKind;
use xtask::client::openapi::{BodyDef, BodyKind, EndpointDef, ParamDef, ParamLocation, extract_endpoints};
use xtask::common::id_mapping::resolve_endpoint_param_id;

#[test]
fn extract_endpoints_fuses_path_level_params_and_normalizes_dto_names() {
    let spec = json!({
        "paths": {
            "/users/{id}": {
                "parameters": [
                    {
                        "name": "id",
                        "in": "path",
                        "required": true,
                        "description": "User identifier",
                        "schema": {
                            "type": "string",
                            "format": "uuid"
                        }
                    }
                ],
                "get": {
                    "operationId": "getUser",
                    "tags": ["Users"],
                    "summary": "Get user by ID",
                    "parameters": [
                        {
                            "name": "includeDeleted",
                            "in": "query",
                            "required": false,
                            "schema": {
                                "type": "boolean"
                            }
                        }
                    ],
                    "responses": {
                        "200": {
                            "description": "User found",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/UserResponseDto"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let endpoints = extract_endpoints(&spec).unwrap();
    assert_eq!(endpoints.len(), 1);

    let expected = EndpointDef {
        description: None,
        responses_docs: vec![("200".to_string(), "User found".to_string())],
        operation_id: "getUser".to_string(),
        method: "get".to_string(),
        path: "/users/{id}".to_string(),
        tags: vec!["Users".to_string()],
        summary: Some("Get user by ID".to_string()),
        params: vec![
            ParamDef {
                description: Some("User identifier".to_string()),
                name: "id".to_string(),
                in_: ParamLocation::Path,
                required: true,
                rust_type: "uuid::Uuid".to_string(),
                is_array: false,
            },
            ParamDef {
                description: None,
                name: "includeDeleted".to_string(),
                in_: ParamLocation::Query,
                required: false,
                rust_type: "bool".to_string(),
                is_array: false,
            },
        ],
        body: None,
        response_type: Some("UserResponseDTO".to_string()),
        paginator: None,
        is_raw_response: false,
        deprecated: false,
        deprecated_since: None,
    };

    assert_eq!(endpoints[0], expected);
}

#[test]
fn extract_endpoints_detects_raw_streaming_json_body_and_deprecated_flag() {
    let spec = json!({
        "paths": {
            "/sync/stream": {
                "post": {
                    "operationId": "getSyncStream",
                    "tags": ["Sync"],
                    "deprecated": true,
                    "requestBody": {
                        "content": {
                            "application/json": {
                                "schema": {
                                    "$ref": "#/components/schemas/SyncConfigDto"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Streaming changes",
                            "content": {
                                "application/octet-stream": {
                                    "schema": {
                                        "type": "string",
                                        "format": "binary"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    });

    let endpoints = extract_endpoints(&spec).unwrap();
    assert_eq!(endpoints.len(), 1);
    let ep = &endpoints[0];

    assert_eq!(ep.operation_id, "getSyncStream");
    assert!(ep.deprecated, "deprecated flag should be extracted");
    assert!(ep.is_raw_response, "octet-stream should be detected as raw response");
    assert_eq!(
        ep.body,
        Some(BodyDef {
            rust_type: "SyncConfigDTO".to_string(),
            kind: BodyKind::Json,
        })
    );
}

#[test]
fn extract_endpoints_detects_multipart_and_form_urlencoded_content_types() {
    let spec = json!({
        "paths": {
            "/assets": {
                "post": {
                    "operationId": "uploadAsset",
                    "tags": ["Assets"],
                    "parameters": [
                        {
                            "name": "tagIds",
                            "in": "query",
                            "required": false,
                            "schema": {
                                "type": "array",
                                "items": {
                                    "type": "string",
                                    "format": "uuid"
                                }
                            }
                        }
                    ],
                    "requestBody": {
                        "content": {
                            "multipart/form-data": {
                                "schema": {
                                    "$ref": "#/components/schemas/AssetUploadDto"
                                }
                            }
                        }
                    },
                    "responses": {
                        "201": { "description": "Created" }
                    }
                }
            },
            "/oauth/mobile-redirect": {
                "post": {
                    "operationId": "logoutOAuth",
                    "tags": ["Authentication"],
                    "requestBody": {
                        "content": {
                            "application/x-www-form-urlencoded": {
                                "schema": {
                                    "$ref": "#/components/schemas/OAuthLogoutDto"
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": { "description": "Logged out" }
                    }
                }
            }
        }
    });

    let endpoints = extract_endpoints(&spec).unwrap();
    assert_eq!(endpoints.len(), 2);

    let upload = endpoints.iter().find(|e| e.operation_id == "uploadAsset").unwrap();
    assert_eq!(upload.params.len(), 1);
    assert_eq!(upload.params[0].name, "tagIds");
    assert_eq!(upload.params[0].rust_type, "Vec<uuid::Uuid>");
    assert!(upload.params[0].is_array);
    assert_eq!(
        upload.body,
        Some(BodyDef {
            rust_type: "AssetUploadDTO".to_string(),
            kind: BodyKind::Multipart,
        })
    );

    let oauth = endpoints.iter().find(|e| e.operation_id == "logoutOAuth").unwrap();
    assert_eq!(
        oauth.body,
        Some(BodyDef {
            rust_type: "OAuthLogoutDTO".to_string(),
            kind: BodyKind::FormUrlEncoded,
        })
    );
}

#[test]
fn memories_search_is_the_only_page_paginator_with_a_size_parameter() {
    let sized: Vec<String> = extract_endpoints(&real_spec())
        .unwrap()
        .into_iter()
        .filter(|endpoint| {
            endpoint.paginator.as_ref().is_some_and(|paginator| {
                matches!(
                    paginator.kind,
                    PaginationKind::DirectPage {
                        size_param: Some(_),
                        ..
                    }
                )
            })
        })
        .map(|endpoint| endpoint.operation_id)
        .collect();

    assert_eq!(
        sized,
        ["searchMemories"],
        "without a size, the page paginator stops after the first page (xtask/src/client/paginator.rs), because \
         `searchMemories` then returns everything. Check in the Immich server what a new endpoint returns without a \
         size before adding it here: with a default size, its paginator would lose every page but the first"
    );
}

#[test]
fn face_endpoints_resolve_id_to_the_entity_the_server_expects() {
    assert_eq!(
        resolve_endpoint_param_id("getFaces", "assets/faces", "id"),
        Some("AssetId")
    );
    assert_eq!(
        resolve_endpoint_param_id("reassignFacesById", "assets/faces", "id"),
        Some("PersonId")
    );
    assert_eq!(
        resolve_endpoint_param_id("deleteFace", "assets/faces", "id"),
        Some("FaceId")
    );
}

fn spec_with_operation(method: &str, operation: &Value) -> Value {
    json!({ "paths": { "/things": { method: operation } } })
}

#[test]
fn unknown_request_content_type_is_an_error_naming_the_route() {
    for content in [json!({ "text/csv": { "schema": { "type": "string" } } }), json!({})] {
        let operation = json!({
            "operationId": "sendThing",
            "requestBody": { "content": content },
            "responses": { "204": { "description": "" } }
        });
        let error = extract_endpoints(&spec_with_operation("post", &operation))
            .expect_err("an unknown content type must be an error")
            .to_string();
        assert!(error.contains("post /things"), "{content}: {error}");
    }
}

fn operation_with(parameters: &Value, body: &Value, response: &Value) -> Value {
    json!({
        "operationId": "doThing",
        "parameters": parameters,
        "requestBody": { "content": { "application/json": { "schema": body } } },
        "responses": { "200": { "content": { "application/json": { "schema": response } } } }
    })
}

/// Each of them would otherwise become a `String` or a `serde_json::Value` that the server or the user cannot read.
#[test]
fn schema_the_client_cannot_express_is_an_error_naming_the_route() {
    let text = json!({ "type": "string" });
    for schema in [
        json!({ "oneOf": [{ "type": "string" }, { "type": "integer" }] }),
        json!({ "allOf": [{ "type": "string" }] }),
        json!({ "anyOf": [{ "type": "string" }, { "type": "integer" }] }),
        json!({ "type": "object", "properties": { "name": { "type": "string" } } }),
        json!({ "type": "array", "items": { "type": "array", "items": { "type": "string" } } }),
        json!({ "type": "array", "items": { "type": ["string", "null"] } }),
        json!({ "type": "array" }),
        json!({}),
    ] {
        let parameter = json!([{ "name": "filter", "in": "query", "schema": schema }]);
        for (place, operation) in [
            ("parameter", operation_with(&parameter, &text, &text)),
            ("body", operation_with(&json!([]), &schema, &text)),
            ("response", operation_with(&json!([]), &text, &schema)),
        ] {
            let error = extract_endpoints(&spec_with_operation("post", &operation))
                .expect_err(&format!("{place} {schema} must be an error"));
            assert!(
                format!("{error:#}").contains("post /things"),
                "{place} {schema}: {error:#}"
            );
        }
    }
}

#[test]
fn free_form_objects_and_inline_enums_are_still_supported() {
    let parameters = json!([{ "name": "kind", "in": "query", "schema": { "type": "string", "enum": ["a"] } }]);
    let free_form = json!({ "type": "object", "additionalProperties": {} });
    let operation = operation_with(&parameters, &free_form, &free_form);
    let endpoints = extract_endpoints(&spec_with_operation("post", &operation)).unwrap();

    assert_eq!(endpoints[0].params[0].rust_type, "String");
    assert_eq!(endpoints[0].response_type.as_deref(), Some("serde_json::Value"));
}

#[test]
fn parameter_the_client_cannot_send_is_an_error_naming_the_route() {
    let cookie = json!([{ "name": "session", "in": "cookie", "schema": { "type": "string" } }]);
    let undeclared = json!([{ "name": "id", "in": "query", "schema": { "type": "string" } }]);
    for (path, parameters, expected) in [
        ("/things", cookie, "session"),
        ("/things/{id}", undeclared, "id"),
        ("/things/{id}.json", json!([]), "{id}.json"),
    ] {
        let operation = json!({ "operationId": "doThing", "parameters": parameters, "responses": {} });
        let spec = json!({ "paths": { path: { "get": operation } } });
        let error = extract_endpoints(&spec).expect_err("must be an error");
        let error = format!("{error:#}");
        assert!(
            error.contains(&format!("get {path}")) && error.contains(expected),
            "{error}"
        );
    }
}

#[test]
fn deprecated_endpoints_name_the_immich_version_as_semver() {
    let since = |version: &str| {
        let spec = json!({
            "paths": { "/jobs": { "get": {
                "operationId": "getJobs",
                "tags": ["Jobs"],
                "deprecated": true,
                "x-immich-history": [
                    { "version": "v1", "state": "Added" },
                    { "version": version, "state": "Deprecated" }
                ],
                "responses": { "204": { "description": "" } }
            } } }
        });
        extract_endpoints(&spec).unwrap().remove(0).deprecated_since
    };

    assert_eq!(since("v3.2.1").as_deref(), Some("3.2.1"));
    assert_eq!(since("v3.3").as_deref(), Some("3.3.0"));
    assert_eq!(since("v1").as_deref(), Some("1.0.0"));
}

#[test]
fn newest_stable_tag_orders_numerically_and_skips_release_candidates() {
    let refs = [
        "refs/tags/v3.4.9",
        "refs/tags/v3.4.10",
        "refs/tags/v3.5.0-rc.1",
        "refs/tags/v3.0.0",
    ];
    assert_eq!(xtask::newest_stable_tag(refs).as_deref(), Some("v3.4.10"));
    assert_eq!(xtask::newest_stable_tag(["refs/tags/v5.0.0-rc.0"]), None);
}
