mod common;

use common::real_spec;
use pretty_assertions::assert_eq;
use serde_json::{Value, json};
use xtask::client::ast::emit_client_module;
use xtask::client::detect_pagination::PaginationKind;
use xtask::client::modules::split_endpoints;
use xtask::client::openapi::{BodyDef, BodyKind, EndpointDef, ParamDef, ParamLocation, extract_endpoints};
use xtask::common::id_mapping::{resolve_endpoint_param_id, resolve_struct_field_id};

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
        "components": { "schemas": { "SyncConfigDto": { "properties": {} } } },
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
            has_cursor: false,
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
            has_cursor: false,
        })
    );

    let oauth = endpoints.iter().find(|e| e.operation_id == "logoutOAuth").unwrap();
    assert_eq!(
        oauth.body,
        Some(BodyDef {
            rust_type: "OAuthLogoutDTO".to_string(),
            kind: BodyKind::FormUrlEncoded,
            has_cursor: false,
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

#[test]
fn passkeys_and_uploads_have_their_own_ids() {
    assert_eq!(
        resolve_endpoint_param_id("getPasskey", "authentication/passkeys", "id"),
        Some("PasskeyId")
    );
    assert_eq!(resolve_struct_field_id("PasskeyResponseDTO", "id"), Some("PasskeyId"));
    assert_eq!(
        resolve_endpoint_param_id("resumeUpload", "assets/uploads", "id"),
        Some("UploadId")
    );
}

fn spec_with_operation(method: &str, operation: &Value) -> Value {
    json!({ "paths": { "/things": { method: operation } } })
}

#[test]
fn http_methods_are_sent_as_declared() {
    for (method, constant) in [
        ("get", "GET"),
        ("post", "POST"),
        ("put", "PUT"),
        ("patch", "PATCH"),
        ("delete", "DELETE"),
        ("options", "OPTIONS"),
        ("head", "HEAD"),
    ] {
        let operation = json!({ "operationId": "doThing", "responses": { "204": { "description": "" } } });
        let endpoints = extract_endpoints(&spec_with_operation(method, &operation)).unwrap();
        let code = emit_client_module("things", &endpoints, &[], &std::collections::HashMap::new()).to_string();
        assert!(
            code.contains(&format!("prepare_request (reqwest :: Method :: {constant} ,")),
            "{method}: {code}"
        );
    }
}

#[test]
fn unknown_http_method_is_an_error_naming_the_route() {
    let operation = json!({ "operationId": "doThing", "responses": { "204": { "description": "" } } });
    let error = extract_endpoints(&spec_with_operation("query", &operation))
        .expect_err("an unknown method must be an error")
        .to_string();
    assert!(error.contains("query") && error.contains("/things"), "{error}");
}

#[test]
fn binary_request_bodies_keep_their_content_type() {
    for content_type in [
        "application/octet-stream",
        "application/partial-upload",
        "application/xml",
    ] {
        let operation = json!({
            "operationId": "sendThing",
            "requestBody": { "content": { content_type: { "schema": { "type": "string", "format": "binary" } } } },
            "responses": { "204": { "description": "" } }
        });
        let endpoints = extract_endpoints(&spec_with_operation("post", &operation)).unwrap();
        assert_eq!(
            endpoints[0].body,
            Some(BodyDef {
                rust_type: "bytes::Bytes".to_string(),
                kind: BodyKind::Binary { content_type },
                has_cursor: false,
            })
        );
    }
}

fn spec_with_json_body(schema: &Value, components: &Value) -> Value {
    json!({
        "components": { "schemas": components },
        "paths": { "/things": { "post": {
            "operationId": "sendThing",
            "requestBody": { "content": { "application/json": { "schema": schema } } },
            "responses": { "204": { "description": "" } }
        } } }
    })
}

#[test]
fn json_body_has_cursor_only_when_its_schema_has_a_cursor_property() {
    let reference = json!({ "$ref": "#/components/schemas/ThingDto" });
    for (properties, expected) in [
        (
            json!({ "cursor": { "type": "string" }, "page": { "type": "number" } }),
            true,
        ),
        (json!({ "page": { "type": "number" } }), false),
    ] {
        let spec = spec_with_json_body(&reference, &json!({ "ThingDto": { "properties": properties } }));
        let endpoints = extract_endpoints(&spec).unwrap();
        assert_eq!(endpoints[0].body.as_ref().map(|body| body.has_cursor), Some(expected));
    }
}

#[test]
fn unresolved_json_body_schema_is_an_error_naming_the_route() {
    let spec = spec_with_json_body(&json!({ "$ref": "#/components/schemas/Missing" }), &json!({}));
    let error = extract_endpoints(&spec)
        .expect_err("an unknown schema must be an error")
        .to_string();
    assert!(error.contains("post /things"), "{error}");
}

#[test]
fn unknown_request_content_type_is_an_error_naming_the_route() {
    for content in [
        json!({ "text/csv": { "schema": { "type": "string" } } }),
        json!({ "application/json": { "schema": { "type": "string" } }, "text/csv": {} }),
        json!({}),
    ] {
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
fn html_responses_are_raw_like_binary_ones() {
    let endpoints = extract_endpoints(&real_spec()).unwrap();
    let preview = endpoints
        .iter()
        .find(|endpoint| endpoint.operation_id == "previewNotificationTemplateAdmin")
        .expect("the template preview");
    assert_eq!(
        (preview.response_type.as_deref(), preview.is_raw_response),
        (Some("crate::ByteStream"), true)
    );
}

#[test]
fn unknown_or_missing_tag_is_an_error_naming_the_route() {
    for tags in [json!(["Gadgets"]), json!([])] {
        let operation = json!({
            "operationId": "doThing", "tags": tags, "responses": { "204": { "description": "" } }
        });
        let endpoints = extract_endpoints(&spec_with_operation("get", &operation)).unwrap();
        let error = split_endpoints(endpoints)
            .expect_err("a tag without a module must be an error")
            .to_string();
        assert!(error.contains("get /things"), "{tags}: {error}");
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

fn upload_operation(responses: &Value) -> Value {
    spec_with_operation("patch", &json!({ "operationId": "doThing", "responses": responses }))
}

#[test]
fn success_response_with_an_upload_header_returns_an_upload_response() {
    let headers = json!({ "Upload-Offset": { "schema": { "type": "integer" } } });
    let asset = json!({ "application/json": { "schema": { "$ref": "#/components/schemas/AssetMediaResponseDto" } } });
    for (responses, expected) in [
        (json!({ "204": { "headers": headers } }), Some("crate::UploadResponse")),
        (
            json!({ "200": { "content": asset }, "201": { "headers": headers } }),
            Some("crate::UploadResponse"),
        ),
        (
            json!({ "104": { "headers": headers }, "204": {}, "409": { "headers": headers } }),
            None,
        ),
        (json!({ "204": { "headers": { "Accept-Patch": {} } } }), None),
    ] {
        let endpoints = extract_endpoints(&upload_operation(&responses)).unwrap();
        assert_eq!(endpoints[0].response_type.as_deref(), expected, "{responses}");
    }
}

#[test]
fn upload_response_the_sdk_cannot_read_is_an_error_naming_the_route() {
    let headers = json!({ "Upload-Offset": {} });
    let album = json!({ "application/json": { "schema": { "$ref": "#/components/schemas/AlbumResponseDto" } } });
    for responses in [
        json!({ "204": { "headers": { "Upload-Offset": {}, "Upload-Expires": {} } } }),
        json!({ "200": { "headers": headers, "content": album } }),
        json!({ "200": { "headers": headers, "content": { "text/plain": {} } } }),
    ] {
        let error = extract_endpoints(&upload_operation(&responses))
            .expect_err("a response the SDK cannot read must be an error")
            .to_string();
        assert!(error.contains("patch /things"), "{responses}: {error}");
    }
}

#[test]
fn upload_routes_return_an_upload_response_or_nothing() {
    let returned: std::collections::BTreeMap<String, Option<String>> = extract_endpoints(&real_spec())
        .unwrap()
        .into_iter()
        .filter(|endpoint| endpoint.path.starts_with("/uploads"))
        .map(|endpoint| (endpoint.operation_id, endpoint.response_type))
        .collect();
    let expected = [
        ("startUpload", Some("crate::UploadResponse")),
        ("resumeUpload", Some("crate::UploadResponse")),
        ("getUploadStatus", Some("crate::UploadResponse")),
        ("getUploadOptions", Some("crate::UploadResponse")),
        ("cancelUpload", None),
        ("uploadSidecar", None),
    ];
    assert_eq!(
        returned,
        expected
            .map(|(name, ty)| (name.to_string(), ty.map(String::from)))
            .into()
    );
}

#[test]
fn upload_docs_show_the_header_values_and_the_conflict_after_a_retry() {
    let endpoints = extract_endpoints(&real_spec()).unwrap();
    let code = emit_client_module("assets/uploads", &endpoints, &[], &std::collections::HashMap::new()).to_string();
    let (resume, start) = code
        .split_once("pub fn resume_upload")
        .expect("resume_upload comes before start_upload");
    for expected in [
        "%c3%a9t%c3%a9",
        "sha=:",
        "alpha",
        "upload_asset",
        "live-photo-video-id=",
        "409",
    ] {
        assert!(start.contains(expected), "{expected} is missing from `start_upload`");
    }
    assert!(
        resume.contains("retried automatically"),
        "the 409 after a retry is missing from `resume_upload`"
    );
}
