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

#[test]
fn an_empty_list_is_no_error() {
    let plugin = plugin_with_fake_database_and_config(Some(r#"{"annotations": {"patient_specific": []}}"#));
    load(plugin.as_ref(), "user", "session").expect("loads");
    get_state(plugin.as_ref(), "user", "session").expect("state");
}
