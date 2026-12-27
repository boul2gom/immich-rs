use immich_models::Redact;
use immich_models::authentication::{LoginCredentialDTO, PinCodeChangeDTO};
use immich_models::users::AppriseNotificationsUpdate;
use pretty_assertions::assert_eq;
use serde_json::json;

#[test]
fn a_secret_is_hidden_alone_and_inside_a_model() {
    let pin = PinCodeChangeDTO::new("654321").password("hunter2");

    assert_eq!(format!("{:?}", pin.new_pin_code), "[REDACTED]");
    assert_eq!(
        format!("{pin:?}"),
        "PinCodeChangeDTO { new_pin_code: [REDACTED], password: Some([REDACTED]), pin_code: None }"
    );
}

#[test]
fn a_secret_keeps_its_value_and_its_wire_format() {
    let login = LoginCredentialDTO::new("me@example.com", "hunter2");
    let wire = json!({ "email": "me@example.com", "password": "hunter2" });

    assert_eq!(serde_json::to_value(&login).unwrap(), wire);
    assert_eq!(serde_json::from_value::<LoginCredentialDTO>(wire).unwrap(), login);
    assert_eq!(login.password.into_inner(), "hunter2");
}

#[test]
fn a_secret_compares_and_converts_like_the_text_it_holds() {
    let mut pin = PinCodeChangeDTO::new("654321");
    pin.password = Some("hunter2".into());

    assert_eq!(pin.new_pin_code, "654321");
    assert_eq!(pin.password, Some(Redact::new("hunter2".to_string())));
    assert_eq!(
        LoginCredentialDTO::new("me@example.com", pin.new_pin_code.clone()).password,
        "654321"
    );
    assert_eq!(pin.set_password(Some("other".to_string())).password.unwrap(), "other");
}

#[test]
fn a_list_of_secrets_can_be_read_emptied_or_left_out() {
    let update = AppriseNotificationsUpdate::new;
    let json = |dto: AppriseNotificationsUpdate| serde_json::to_value(dto).unwrap();

    assert_eq!(json(update()), json!({}));
    assert_eq!(json(update().urls(Vec::<String>::new())), json!({ "urls": [] }));
    assert_eq!(
        update().urls(["tgram://hunter2/42"]).urls.unwrap().expose(),
        &["tgram://hunter2/42"]
    );
}
