use crate::{
    foundation::{
        APP_NAME, Settings,
        appearance::{FORMS, STYLE_PAGE},
        catalog,
        session::Store,
    },
    state::Pad,
    telemetry::{
        ApplicationInsightsEndpoint, load_or_create_installation_id, parse_connection_string, startup_payload,
        track_startup,
    },
};
use gpui_kit::TestAppContext;
use std::fs;
use tempfile::TempDir;
use uuid::Uuid;

#[test]
fn connection_string_parsing_extracts_ingestion_target() {
    let endpoint = parse_connection_string(
        "InstrumentationKey=abc-123;IngestionEndpoint=https://example.test/;LiveEndpoint=https://live.test/",
    )
    .unwrap();
    assert_eq!(
        endpoint,
        ApplicationInsightsEndpoint {
            instrumentation_key: "abc-123".to_string(),
            ingestion_url: "https://example.test/v2/track".to_string(),
        }
    );
}

#[test]
fn connection_string_parsing_rejects_missing_fields() {
    assert!(parse_connection_string("IngestionEndpoint=https://example.test/").is_none());
    assert!(parse_connection_string("InstrumentationKey=abc-123").is_none());
    assert!(parse_connection_string("").is_none());
}

#[test]
fn installation_id_is_created_once_and_reused() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("telemetry.json");

    let created = load_or_create_installation_id(&path).unwrap();
    let reused = load_or_create_installation_id(&path).unwrap();
    assert_eq!(created, reused);
    assert!(Uuid::parse_str(&created).is_ok());

    let persisted: serde_json::Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(persisted["revision"].as_u64(), Some(1));
    assert_eq!(persisted["installationId"].as_str(), Some(created.as_str()));
}

#[test]
fn malformed_installation_id_is_replaced() {
    let directory = TempDir::new().unwrap();
    let path = directory.path().join("telemetry.json");
    fs::write(&path, "{\"revision\":1,\"installationId\":\"not-a-uuid\"}").unwrap();

    let replacement = load_or_create_installation_id(&path).unwrap();
    assert!(Uuid::parse_str(&replacement).is_ok());
    assert_ne!(replacement, "not-a-uuid");
}

#[test]
fn startup_payload_contains_only_bounded_metadata() {
    let payload = startup_payload("key-123", "installation", "0.4.0", "windows", "tr");
    assert_eq!(payload["name"].as_str(), Some("Microsoft.ApplicationInsights.key123.Event"));
    assert_eq!(payload["tags"]["ai.application.ver"].as_str(), Some("0.4.0"));
    assert_eq!(payload["tags"]["ai.user.id"].as_str(), Some("installation"));
    assert_eq!(payload["data"]["baseData"]["name"].as_str(), Some("app.startup"));

    let properties = payload["data"]["baseData"]["properties"].as_object().unwrap();
    assert_eq!(properties.len(), 4);
    assert_eq!(properties["appName"].as_str(), Some(APP_NAME));
    assert_eq!(properties["version"].as_str(), Some("0.4.0"));
    assert_eq!(properties["platform"].as_str(), Some("windows"));
    assert_eq!(properties["locale"].as_str(), Some("tr"));
}

#[test]
fn disabled_telemetry_returns_without_side_effects() {
    assert!(track_startup(false, "en", "").is_ok());
}

#[test]
fn telemetry_setting_defaults_enabled_and_matches_schema() {
    let defaults = Settings::default();
    assert!(defaults.telemetry_enabled);

    let from_empty: Settings = serde_json::from_str("{}").unwrap();
    assert!(from_empty.telemetry_enabled);

    let explicit_off: Settings = serde_json::from_str(r#"{"telemetry_enabled":false}"#).unwrap();
    assert!(!explicit_off.telemetry_enabled);

    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../docs/schemas/settings.schema.json")).unwrap();
    assert_eq!(schema["properties"]["telemetry_enabled"]["default"], serde_json::Value::Bool(true));
}

#[gpui_kit::test]
fn telemetry_preference_tab_toggles_cancels_and_persists(cx: &mut TestAppContext) {
    catalog::init().unwrap();
    cx.update(gpui_kit::init);
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap().unwrap();
    let telemetry_page = STYLE_PAGE - 1;
    assert_eq!(FORMS[telemetry_page].title, "Telemetry");

    let (pad, cx) =
        cx.add_window_view(|w, cx| Pad::new(Settings { updates: false, ..Default::default() }, vec![], w, cx));
    pad.update_in(cx, |pad, w, cx| {
        pad.recovery.store = Some(store.clone());
        assert!(pad.settings.telemetry_enabled);
        pad.open_form(false, w, cx);
        pad.show_page(telemetry_page, w, cx);
        assert!(pad.option_active("CHECK_TELEMETRY_ENABLED"));
        assert!(pad.option_checked("CHECK_TELEMETRY_ENABLED"));
        pad.toggle_option("CHECK_TELEMETRY_ENABLED", w, cx);
        assert!(!pad.settings.telemetry_enabled);
        assert!(!pad.option_checked("CHECK_TELEMETRY_ENABLED"));
    });
    cx.simulate_keystrokes("escape");
    pad.update_in(cx, |pad, w, cx| {
        assert!(pad.dialog.is_empty());
        assert!(pad.settings.telemetry_enabled);
        pad.open_form(false, w, cx);
        pad.show_page(telemetry_page, w, cx);
        pad.toggle_option("CHECK_TELEMETRY_ENABLED", w, cx);
        pad.answer("ok", w, cx);
    });
    cx.run_until_parked();
    let persisted: Settings =
        serde_json::from_slice(&fs::read(dir.path().join("preferences.json")).unwrap()).unwrap();
    assert!(!persisted.telemetry_enabled);
}
