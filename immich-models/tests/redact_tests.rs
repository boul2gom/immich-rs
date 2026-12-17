use std::collections::HashSet;

use immich_models::Redact;
use immich_models::authentication::{LoginCredentialDTO, LoginResponseDTO, PinCodeChangeDTO, SignUpDTO};
use immich_models::redact::REDACTED;

const SECRET: &str = "s3cr3t-value-that-must-never-leak";

#[test]
fn redact_hides_the_value_in_debug_display_and_pretty_debug() {
    let secret = Redact::new(SECRET.to_string());

    assert_eq!(format!("{secret:?}"), REDACTED);
    assert_eq!(format!("{secret}"), REDACTED);
    assert_eq!(format!("{secret:#?}"), REDACTED);
    assert_eq!(REDACTED, "<redacted>");

    let wrapped = Some(secret);
    assert_eq!(format!("{wrapped:?}"), "Some(<redacted>)");
}

#[test]
fn redact_exposes_the_value_only_on_purpose() {
    let secret = Redact::new(SECRET.to_string());

    assert_eq!(secret.expose(), SECRET);
    assert_eq!(secret.clone().into_inner(), SECRET);
}

#[test]
fn redact_keeps_the_traits_of_the_wrapped_type() {
    let a: Redact<String> = SECRET.into();
    let b: Redact<String> = SECRET.to_string().into();
    let c = Redact::from(&SECRET.to_string());
    let other = Redact::new("other".to_string());

    assert_eq!(a, b);
    assert_eq!(a, c);
    assert_ne!(a, other);
    assert!(other < a, "ordering follows the wrapped value");
    assert_eq!(Redact::<String>::default().expose(), "");

    let set: HashSet<Redact<String>> = [a, b, other].into_iter().collect();
    assert_eq!(set.len(), 2, "hashing follows the wrapped value");

    let parsed: Redact<String> = SECRET.parse().expect("String parses infallibly");
    assert_eq!(parsed.expose(), SECRET);
    let number: Redact<u32> = "42".parse().expect("valid number");
    assert_eq!(*number.expose(), 42);
}

#[test]
fn redact_converts_from_every_common_text_type() {
    use std::borrow::Cow;

    let from_string: Redact<String> = SECRET.to_string().into();
    let from_str: Redact<String> = SECRET.into();
    let from_string_ref: Redact<String> = (&SECRET.to_string()).into();
    let from_borrowed_cow: Redact<String> = Cow::Borrowed(SECRET).into();
    let from_owned_cow: Redact<String> = Cow::<str>::Owned(SECRET.to_string()).into();
    let from_box: Redact<String> = Box::<str>::from(SECRET).into();

    for converted in [from_str, from_string_ref, from_borrowed_cow, from_owned_cow, from_box] {
        assert_eq!(converted, from_string);
        assert_eq!(converted.expose(), SECRET);
    }

    // The same conversions work through the generated `impl Into<Redact<String>>` parameters.
    let sign_up = SignUpDTO::new("jane@example.com", "Jane", Cow::Borrowed(SECRET));
    assert_eq!(sign_up.password.expose(), SECRET);
    let sign_up = SignUpDTO::new("jane@example.com", "Jane", Box::<str>::from(SECRET));
    assert_eq!(sign_up.password.expose(), SECRET);
}

#[test]
fn redact_serializes_exactly_like_the_wrapped_value() {
    let secret = Redact::new(SECRET.to_string());

    let json = serde_json::to_string(&secret).expect("serialize");
    assert_eq!(json, serde_json::to_string(SECRET).expect("serialize plain"));

    let back: Redact<String> = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(back, secret);
}

#[test]
fn login_credentials_never_leak_the_password_but_still_serialize_it() {
    let creds = LoginCredentialDTO::new("jane@example.com", SECRET);

    for rendered in [format!("{creds:?}"), format!("{creds:#?}")] {
        assert!(!rendered.contains(SECRET), "password leaked: {rendered}");
        assert!(rendered.contains("<redacted>"), "{rendered}");
        assert!(rendered.contains("jane@example.com"), "non-secret fields stay visible");
    }

    let json = serde_json::to_value(&creds).expect("serialize");
    assert_eq!(
        json["password"], SECRET,
        "the request body must carry the real password"
    );
    assert_eq!(json["email"], "jane@example.com");
}

#[test]
fn login_response_never_leaks_the_access_token() {
    let response: LoginResponseDTO = serde_json::from_value(serde_json::json!({
        "accessToken": SECRET,
        "isAdmin": false,
        "isOnboarded": true,
        "name": "Jane",
        "profileImagePath": "",
        "shouldChangePassword": false,
        "userEmail": "jane@example.com",
        "userId": "7b5f0c1e-9a3d-4e2b-8c6f-1d2e3f4a5b6c",
    }))
    .expect("wire format is unchanged");

    assert_eq!(response.access_token.expose(), SECRET);
    let rendered = format!("{response:?}");
    assert!(!rendered.contains(SECRET), "access token leaked: {rendered}");
    assert!(rendered.contains("Jane"), "non-secret fields stay visible");
}

#[test]
fn optional_secret_fields_are_redacted_and_report_presence() {
    let change = PinCodeChangeDTO::new("654321").password(SECRET).pin_code("123456");
    let rendered = format!("{change:?}");

    assert!(!rendered.contains(SECRET), "{rendered}");
    assert!(!rendered.contains("654321"), "{rendered}");
    assert!(!rendered.contains("123456"), "{rendered}");
    assert!(
        rendered.contains("Some(<redacted>)"),
        "presence stays visible: {rendered}"
    );

    let without = PinCodeChangeDTO::new("654321");
    let rendered = format!("{without:?}");
    assert!(rendered.contains("password: None"), "absence stays visible: {rendered}");
}

#[test]
fn sign_up_constructor_accepts_plain_strings_and_redacts_the_password() {
    let sign_up = SignUpDTO::new("jane@example.com", "Jane", SECRET.to_string());

    assert_eq!(sign_up.password.expose(), SECRET);
    assert!(!format!("{sign_up:?}").contains(SECRET));
}
