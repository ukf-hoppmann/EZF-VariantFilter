//! A missing or unusable `annotations.patient_specific` makes every endpoint answer with the same
//! configuration error; an empty list does not.
#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ filter, get_state, get_table, load, plugin_with_fake_database_and_config };
use PluginContracts::ApiContract::PluginEndpointError;

fn assert_configuration_error(result: Result<impl std::fmt::Debug, PluginEndpointError>) {
    let error = result.expect_err("a configuration error");
    assert_eq!(error.code, "variant_filter_configuration_invalid", "{error:?}");
    assert_eq!(error.status, 500);
    let detail = error.detailed_message.expect("detail");
    assert!(detail.contains("annotations.patient_specific"), "{detail}");
}

#[test]
fn every_endpoint_reports_a_missing_entry() {
    for config in [None, Some("{}"), Some(r#"{"annotations": {}}"#), Some(r#"{"annotations": {"patient_specific": 3}}"#)] {
        let plugin = plugin_with_fake_database_and_config(config);
        assert_configuration_error(load(plugin.as_ref(), "user", "session"));
        assert_configuration_error(filter(plugin.as_ref(), "user", "session"));
        assert_configuration_error(get_state(plugin.as_ref(), "user", "session"));
        assert_configuration_error(get_table(plugin.as_ref(), "user", "session", None));
    }
}

fn warning_codes(warnings: &serde_json::Value) -> Vec<String> {
    warnings
        .as_array()
        .expect("warnings")
        .iter()
        .map(|warning| warning["code"].as_str().expect("code").to_owned())
        .collect()
}

#[test]
fn an_empty_list_loads_with_a_warning_that_the_state_keeps() {
    let plugin = plugin_with_fake_database_and_config(Some(r#"{"annotations": {"patient_specific": []}}"#));
    let response = load(plugin.as_ref(), "user", "session").expect("loads");
    let body: serde_json::Value = serde_json::from_slice(&response.body).expect("json");
    let codes = warning_codes(&body["warnings"]);
    assert!(codes.contains(&"PATIENT_SPECIFIC_ANNOTATIONS_EMPTY".to_owned()), "{codes:?}");
    let warning = body["warnings"].as_array().unwrap().iter()
        .find(|warning| warning["code"] == "PATIENT_SPECIFIC_ANNOTATIONS_EMPTY").unwrap();
    assert!(warning["patient_id"].is_null() && warning["analysis_id"].is_null());

    let state = get_state(plugin.as_ref(), "user", "session").expect("state");
    assert!(warning_codes(&state["warnings"]).contains(&"PATIENT_SPECIFIC_ANNOTATIONS_EMPTY".to_owned()));
}

#[test]
fn a_filled_list_loads_without_the_empty_list_warning() {
    let plugin = plugin_with_fake_database_and_config(Some(fake_host::TEST_CONFIG));
    let response = load(plugin.as_ref(), "user", "session").expect("loads");
    let body: serde_json::Value = serde_json::from_slice(&response.body).expect("json");
    assert!(!warning_codes(&body["warnings"]).contains(&"PATIENT_SPECIFIC_ANNOTATIONS_EMPTY".to_owned()));
}
