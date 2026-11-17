//! Checks the answers of `/filterSnvData` for invalid requests: the status and codes stay as
//! documented in docs/techdocs/interfaces.md (R-ERR-1, R-ERR-2).

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ call, load, plugin_with_fake_database, request };
use PluginContracts::ApiContract::PluginHttpMethod;
use uuid::Uuid;

const SESSION: &str = "session-filter-errors";
const USER: &str = "user-a";

fn post_filter(body: Vec<u8>) -> PluginContracts::ApiContract::PluginEndpointError {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("load succeeds");
    call(
        &*plugin,
        request("filter-snv-data", PluginHttpMethod::Post, "/filterSnvData", body, USER, SESSION)
    ).expect_err("must be refused")
}

#[test]
fn a_body_that_is_not_filter_settings_is_invalid_filter_settings() {
    let error = post_filter(b"not json".to_vec());

    assert_eq!((error.status, error.code.as_str()), (400, "invalid_filter_settings"));
}

#[test]
fn an_unknown_index_patient_is_an_invalid_filter_request() {
    let settings = VariantFilter::Domain::SnvFilter::FilterSettings {
        index_uuid: Uuid::from_u128(999_999),
        ..Default::default()
    };
    let error = post_filter(serde_json::to_vec(&settings).expect("body"));

    assert_eq!((error.status, error.code.as_str()), (400, "invalid_filter_request"));
}

#[test]
fn an_invalid_setting_is_an_invalid_filter_request() {
    let mut settings = VariantFilter::Domain::SnvFilter::FilterSettings {
        index_uuid: fake_host::PATIENT,
        ..Default::default()
    };
    settings.simple_filter_parameter.max_frequency = Some(1.5);
    let error = post_filter(serde_json::to_vec(&settings).expect("body"));

    assert_eq!((error.status, error.code.as_str()), (400, "invalid_filter_request"));
}
