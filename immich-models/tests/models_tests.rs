use std::mem::size_of;
use std::str::FromStr;

use immich_models::activities::{ReactionLevel, ReactionType};
use immich_models::albums::{AlbumUserRole, AssetOrder, BulkIdErrorReason, CreateAlbumDTO};
use immich_models::assets::{AssetEditActionItemParameters, ExifResponseDTO, UpdateAssetDTO};
use immich_models::authentication::{AuthCodeExchangeDTO, LoginCredentialDTO, LoginResponseDTO};
use immich_models::id::{
    ActivityId, AlbumId, ApiKeyId, AssetFileId, AssetId, ClusterGroupId, DuplicateId, FaceId, LibraryId, MemoryId,
    NotificationId, PartnerId, PasskeyId, PersonId, PluginId, SessionId, SharedLinkId, StackId, TagId, UploadId,
    UserId, WorkflowId,
};
use immich_models::libraries::{CreateLibraryDTO, LibraryResponseDTO, UpdateLibraryDTO};
use immich_models::queues::QueueJobResponseDTO;
use immich_models::search::{MetadataSearchDTO, NumberFilterNullable, SearchFilter};
use immich_models::server::ServerFeatureLevel;
use immich_models::shared_links::SharedLinkEditDTO;
use immich_models::sync::SyncUserMetadataV1;
use immich_models::system::config::{AdminConfigFieldDTO, HlsVideoResolution};
use immich_models::tags::TagCreateDTO;
use immich_models::users::AppriseNotificationsUpdate;
use immich_models::users::admin::{UserAdminCreateDTO, UserAdminUpdateDTO};
use pretty_assertions::assert_eq;
use serde_json::json;

#[test]
fn enum_forward_compatibility_preserves_unknown_server_variants_losslessly() {
    let unknown_reaction: ReactionType =
        serde_json::from_str("\"super_like_future_feature\"").expect("unknown enum value must deserialize");
    assert_eq!(
        unknown_reaction,
        ReactionType::Unknown("super_like_future_feature".to_string())
    );
    assert_eq!(unknown_reaction.as_str(), "super_like_future_feature");
    assert_eq!(unknown_reaction.to_string(), "super_like_future_feature");
    assert_eq!(
        serde_json::to_string(&unknown_reaction).expect("re-serialize unknown reaction"),
        "\"super_like_future_feature\""
    );

    let unknown_role: AlbumUserRole = serde_json::from_str("\"moderator\"").expect("unknown role must deserialize");
    assert_eq!(unknown_role, AlbumUserRole::Unknown("moderator".to_string()));
    assert_eq!(
        serde_json::to_string(&unknown_role).expect("re-serialize unknown role"),
        "\"moderator\""
    );

    let unknown_order: AssetOrder =
        serde_json::from_str("\"random_shuffled\"").expect("unknown order must deserialize");
    assert_eq!(unknown_order, AssetOrder::Unknown("random_shuffled".to_string()));
}

#[test]
fn enum_with_existing_unknown_variant_uses_unknown_value_fallback_without_collision() {
    let explicit_unknown: BulkIdErrorReason =
        serde_json::from_str("\"unknown\"").expect("known 'unknown' variant must deserialize");
    assert_eq!(explicit_unknown, BulkIdErrorReason::Unknown);
    assert_eq!(explicit_unknown.as_str(), "unknown");

    let novel_reason: BulkIdErrorReason =
        serde_json::from_str("\"quota_reached\"").expect("novel server reason must deserialize");
    assert_eq!(
        novel_reason,
        BulkIdErrorReason::UnknownValue("quota_reached".to_string())
    );
    assert_eq!(
        serde_json::to_string(&novel_reason).expect("re-serialize novel reason"),
        "\"quota_reached\""
    );
}

#[test]
fn untagged_oneof_union_deserializes_unknown_payload_without_failing() {
    let payload = serde_json::json!({
        "futureFilter": "sepia",
        "intensity": 42
    });
    let serialized = serde_json::to_string(&payload).expect("serialize json value");
    let parsed: AssetEditActionItemParameters =
        serde_json::from_str(&serialized).expect("unknown untagged union variant must fall back to Unknown(Value)");

    assert_eq!(parsed, AssetEditActionItemParameters::Unknown(payload.clone()));
    let round_trip: serde_json::Value =
        serde_json::from_str(&serde_json::to_string(&parsed).expect("re-serialize union")).expect("parse json");
    assert_eq!(round_trip, payload);
}

#[test]
fn enum_display_and_from_str_round_trip_known_and_unknown_strings() {
    let role = AlbumUserRole::Editor;
    let json = serde_json::to_string(&role).expect("serialize role");
    assert_eq!(json, "\"editor\"");

    let deserialized: AlbumUserRole = serde_json::from_str(&json).expect("deserialize role");
    assert_eq!(deserialized, role);

    assert_eq!("editor".parse::<AlbumUserRole>().unwrap(), AlbumUserRole::Editor);
    assert_eq!(
        "custom_role".parse::<AlbumUserRole>().unwrap(),
        AlbumUserRole::Unknown("custom_role".to_string())
    );
    assert_eq!(ReactionLevel::Album.to_string(), "album");
}

#[test]
fn optional_non_required_fields_are_omitted_while_required_nullable_fields_serialize_null() {
    let create_lib = CreateLibraryDTO::new(uuid::Uuid::nil());
    let create_json: serde_json::Value = serde_json::to_value(&create_lib).expect("serialize CreateLibraryDTO");
    assert_eq!(
        create_json,
        serde_json::json!({ "ownerId": "00000000-0000-0000-0000-000000000000" })
    );

    let ts = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00Z")
        .expect("valid timestamp")
        .with_timezone(&chrono::Utc);
    let lib_resp = LibraryResponseDTO::new(
        10,
        ts,
        ["*.tmp"],
        uuid::Uuid::nil(),
        ["/photos"],
        "Main Library",
        uuid::Uuid::nil(),
        ts,
    );
    let resp_json: serde_json::Value = serde_json::to_value(&lib_resp).expect("serialize LibraryResponseDTO");
    assert_eq!(resp_json["refreshedAt"], serde_json::Value::Null);
}

#[test]
fn dto_constructor_and_builders_accept_typed_ids_and_slices() {
    let raw_id = uuid::Uuid::nil();
    let album = CreateAlbumDTO::new("Summer Roadtrip")
        .description("Across Europe")
        .asset_ids([raw_id]);

    assert_eq!(album.album_name, "Summer Roadtrip");
    assert_eq!(album.description, Some(Some("Across Europe".to_string())));
    assert_eq!(album.asset_ids, vec![AssetId::from(raw_id)]);

    let cleared = album.set_description(None);
    assert_eq!(cleared.description, None);
}

#[test]
fn tag_and_user_dtos_accept_plain_strings_including_local_self_hosted_domains() {
    let tag = TagCreateDTO::new("Family").color("#FF5733");
    let json = serde_json::to_string(&tag).expect("serialize TagCreateDTO");
    let deserialized: TagCreateDTO = serde_json::from_str(&json).expect("deserialize TagCreateDTO");
    assert_eq!(deserialized, tag);

    // Self-hosted instances frequently use non-RFC `.local` or bare-hostname addresses
    let local_admin = UserAdminCreateDTO::new("admin@localhost")
        .name("Local Admin")
        .password("securePassword123!")
        .should_change_password(false)
        .quota_size_in_bytes(10_000_000_000_i64);

    let admin_json = serde_json::to_string(&local_admin).expect("serialize UserAdminCreateDTO");
    let round_trip: UserAdminCreateDTO = serde_json::from_str(&admin_json).expect("deserialize non-RFC local email");
    assert_eq!(round_trip, local_admin);
}

#[test]
fn all_twenty_two_id_newtypes_are_repr_transparent_and_preserve_uuid_wire_format() {
    assert_eq!(size_of::<AssetId>(), size_of::<uuid::Uuid>());
    assert_eq!(size_of::<Option<AssetId>>(), size_of::<Option<uuid::Uuid>>());

    let raw_uuid = uuid::Uuid::parse_str("a1b2c3d4-e5f6-4a1b-8c2d-3e4f5a6b7c8d").unwrap();
    let asset_id = AssetId::new(raw_uuid);

    assert_eq!(*asset_id, raw_uuid);
    assert_eq!(asset_id.into_inner(), raw_uuid);
    assert_eq!(asset_id.as_uuid(), &raw_uuid);
    assert_eq!(AssetId::from(raw_uuid), asset_id);
    assert_eq!(uuid::Uuid::from(asset_id), raw_uuid);
    assert_eq!(asset_id.to_string(), "a1b2c3d4-e5f6-4a1b-8c2d-3e4f5a6b7c8d");
    assert_eq!(
        AssetId::from_str("a1b2c3d4-e5f6-4a1b-8c2d-3e4f5a6b7c8d").unwrap(),
        asset_id
    );
    assert_eq!(
        AssetId::parse_str("a1b2c3d4-e5f6-4a1b-8c2d-3e4f5a6b7c8d").unwrap(),
        asset_id
    );
    assert!("not-a-uuid".parse::<AssetId>().is_err());

    let json_asset = serde_json::to_string(&asset_id).unwrap();
    assert_eq!(json_asset, "\"a1b2c3d4-e5f6-4a1b-8c2d-3e4f5a6b7c8d\"");
    assert_eq!(serde_json::from_str::<AssetId>(&json_asset).unwrap(), asset_id);

    // Exhaustively verify all 22 domain ID newtypes construct from Uuid and serialize identically
    let serialized_all = [
        serde_json::to_string(&ActivityId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&AlbumId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&ApiKeyId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&AssetFileId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&AssetId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&ClusterGroupId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&DuplicateId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&FaceId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&LibraryId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&MemoryId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&NotificationId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&PartnerId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&PasskeyId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&PersonId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&PluginId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&SessionId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&SharedLinkId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&StackId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&TagId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&UploadId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&UserId::from(raw_uuid)).unwrap(),
        serde_json::to_string(&WorkflowId::from(raw_uuid)).unwrap(),
    ];

    for wire in serialized_all {
        assert_eq!(wire, json_asset);
    }
}

#[test]
fn rejected_asset_rating_is_readable() {
    let exif: ExifResponseDTO = serde_json::from_str(r#"{"rating": -1}"#).unwrap();
    assert_eq!(exif.rating, Some(-1));
}

#[test]
fn unknown_hls_resolution_round_trips() {
    let res: HlsVideoResolution = serde_json::from_str("4320").unwrap();
    assert_eq!(serde_json::to_string(&res).unwrap(), "4320");
    assert_eq!(HlsVideoResolution::VALUE_1080, HlsVideoResolution(1080));
    assert_eq!(ServerFeatureLevel::PASSKEYS, ServerFeatureLevel(2));
}

#[test]
fn shared_link_password_has_three_states() {
    let json = |dto: SharedLinkEditDTO| serde_json::to_value(dto).unwrap();
    assert_eq!(json(SharedLinkEditDTO::new()), json!({}));
    assert_eq!(json(SharedLinkEditDTO::new().password("x")), json!({"password": "x"}));
    assert_eq!(
        json(SharedLinkEditDTO::new().set_password(Some("x".into()))),
        json!({"password": "x"})
    );
    assert_eq!(
        json(SharedLinkEditDTO::new().password("x").set_password(None)),
        json!({})
    );
    assert_eq!(
        json(SharedLinkEditDTO::new().password_null()),
        json!({"password": null})
    );
}

#[test]
fn absent_and_null_survive_a_round_trip() {
    for raw in ["{}", r#"{"password":null}"#, r#"{"password":"x"}"#] {
        let dto: SharedLinkEditDTO = serde_json::from_str(raw).unwrap();
        assert_eq!(serde_json::to_string(&dto).unwrap(), raw);
    }
}

#[test]
fn unrated_filter_is_expressible() {
    let filter = SearchFilter::new().rating(NumberFilterNullable::new().eq_null());
    let search = serde_json::to_value(MetadataSearchDTO::new().filter(filter)).unwrap();
    assert_eq!(search["filter"], json!({"rating": {"eq": null}}));

    let clear = serde_json::to_value(UpdateAssetDTO::new().rating_null()).unwrap();
    assert_eq!(clear, json!({"rating": null}));
}

#[test]
fn update_lists_distinguish_absent_from_empty() {
    let json = |dto: UpdateLibraryDTO| serde_json::to_value(dto).unwrap();
    assert_eq!(json(UpdateLibraryDTO::new()), json!({}));
    assert_eq!(
        json(UpdateLibraryDTO::new().exclusion_patterns(["**/tmp/**"])),
        json!({"exclusionPatterns": ["**/tmp/**"]})
    );
    assert_eq!(
        json(UpdateLibraryDTO::new().exclusion_patterns(Vec::<String>::new())),
        json!({"exclusionPatterns": []})
    );
    assert_eq!(
        json(
            UpdateLibraryDTO::new()
                .exclusion_patterns(["a"])
                .set_exclusion_patterns(None)
        ),
        json!({})
    );
}

#[test]
fn debug_never_prints_secrets() {
    let login = format!("{:?}", LoginCredentialDTO::new("me@example.com", "hunter2"));
    assert!(login.contains("me@example.com") && login.contains("[REDACTED]") && !login.contains("hunter2"));

    let edit = |dto: SharedLinkEditDTO| format!("{dto:?}");
    assert!(edit(SharedLinkEditDTO::new()).contains("password: None"));
    assert!(edit(SharedLinkEditDTO::new().password_null()).contains("password: Some(None)"));
    let set = edit(SharedLinkEditDTO::new().password("hunter2"));
    assert!(set.contains(r#"password: Some(Some("[REDACTED]"))"#) && !set.contains("hunter2"));
}

#[test]
fn redacted_debug_keeps_the_derived_layout() {
    assert_eq!(
        format!("{:#?}", LoginCredentialDTO::new("me@example.com", "hunter2")),
        "LoginCredentialDTO {\n    email: \"me@example.com\",\n    password: \"[REDACTED]\",\n}"
    );
    let update = |dto: UserAdminUpdateDTO| format!("{dto:?}");
    assert!(update(UserAdminUpdateDTO::new()).contains("password: None"));
    assert!(update(UserAdminUpdateDTO::new().password("hunter2")).contains(r#"password: Some("[REDACTED]")"#));
}

#[test]
fn debug_never_prints_the_licence_key_of_synced_user_metadata() {
    let metadata: SyncUserMetadataV1 = serde_json::from_value(json!({
        "key": "license",
        "userId": "a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6",
        "value": { "licenseKey": "IMCL-hunter2" }
    }))
    .expect("user metadata must deserialize");
    let printed = format!("{metadata:?}");
    assert!(
        printed.contains(r#"value: "[REDACTED]""#) && !printed.contains("hunter2"),
        "{printed}"
    );
}

#[test]
fn debug_never_prints_the_password_of_a_queued_job() {
    let job: QueueJobResponseDTO = serde_json::from_value(json!({
        "name": "NotifyUserSignup",
        "timestamp": 1,
        "data": { "password": "hunter2" }
    }))
    .expect("job must deserialize");
    let printed = format!("{job:?}");
    assert!(
        printed.contains(r#"data: "[REDACTED]""#) && !printed.contains("hunter2"),
        "{printed}"
    );
}

#[test]
fn debug_never_prints_apprise_urls_one_time_codes_or_config_values() {
    let apprise = AppriseNotificationsUpdate::new().urls(["tgram://hunter2/42"]);
    let exchange = AuthCodeExchangeDTO::new("hunter2-code", "hunter2-verifier");
    let field: AdminConfigFieldDTO = serde_json::from_value(json!({
        "key": "notifications.smtp.transport.password",
        "envName": "IMMICH_SMTP_PASSWORD",
        "isEditable": true,
        "value": "hunter2",
        "sources": [{ "source": "database", "value": { "nested": "hunter2" } }]
    }))
    .expect("config field must deserialize");

    for printed in [
        format!("{apprise:?}"),
        format!("{exchange:?}"),
        format!("{field:?}"),
        format!("{:?}", field.sources),
    ] {
        assert!(
            printed.contains("[REDACTED]") && !printed.contains("hunter2"),
            "{printed}"
        );
    }
}

#[test]
fn v4_null_names_are_readable_and_sendable() {
    let login: LoginResponseDTO = serde_json::from_value(json!({
        "accessToken": "token", "isAdmin": false, "isOnboarded": true, "name": null, "profileImagePath": null,
        "shouldChangePassword": false, "userEmail": "me@example.com",
        "userId": "a1a2a3a4-b1b2-4c1c-8d1d-d1d2d3d4d5d6"
    }))
    .expect("a login without a name must deserialize");
    assert_eq!((login.name, login.profile_image_path), (None, None));

    let json = |dto: UserAdminUpdateDTO| serde_json::to_value(dto).unwrap();
    assert_eq!(json(UserAdminUpdateDTO::new()), json!({}));
    assert_eq!(json(UserAdminUpdateDTO::new().name_null()), json!({ "name": null }));
}
