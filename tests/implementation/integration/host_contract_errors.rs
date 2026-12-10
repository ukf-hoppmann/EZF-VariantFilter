//! Checks the failures of the host contract through the fake host (R-ERR-1): a cancelled call
//! and an unknown endpoint answer as before, now through the one translation.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use PluginContracts::{
    ApiContract::{ PluginCancellation, PluginHttpMethod },
    PluginAbi::PluginCancellationV2,
};

unsafe extern "C" fn always_cancelled(_context: *const std::ffi::c_void) -> bool {
    true
}

#[test]
fn a_cancelled_call_answers_499_plugin_cancelled() {
    let plugin = fake_host::plugin_with_fake_database();
    let cancellation = PluginCancellation::from_abi(PluginCancellationV2 {
        context: std::ptr::null(),
        is_cancelled: always_cancelled,
    });
    let request = fake_host::request("get-snv-state", PluginHttpMethod::Get, "/getSnvState", Vec::new(), "user-1", "session-1");

    let error = plugin.handle_endpoint(request, &cancellation).expect_err("cancelled call fails");

    assert_eq!(error.status, 499);
    assert_eq!(error.code, "plugin_cancelled");
    assert_eq!(error.user_message, "plugin call cancelled");
    assert_eq!(hint(&error), serde_json::json!({ "severity": "info", "behavior": "transient" }));
}

#[test]
fn an_unknown_endpoint_answers_404_with_its_id_in_the_detail() {
    let plugin = fake_host::plugin_with_fake_database();
    let request = fake_host::request("no-such-endpoint", PluginHttpMethod::Get, "/x", Vec::new(), "user-1", "session-1");

    let error = fake_host::call(plugin.as_ref(), request).expect_err("unknown endpoint fails");

    assert_eq!(error.status, 404);
    assert_eq!(error.code, "plugin_endpoint_not_supported");
    assert_eq!(error.user_message, "The plugin endpoint is not supported");
    assert_eq!(error.detailed_message.as_deref(), Some("Unknown endpoint id 'no-such-endpoint'"));
}

/// The display hint of an answer as the UI receives it.
fn hint(error: &PluginContracts::ApiContract::PluginEndpointError) -> serde_json::Value {
    serde_json::to_value(error).expect("the answer serializes")["display_handling"].clone()
}

#[test]
fn an_error_at_every_endpoint_carries_display_handling() {
    let plugin = fake_host::plugin_with_fake_database();
    fake_host::load(plugin.as_ref(), "user-a", "session-1").expect("load succeeds");
    let warning = serde_json::json!({ "severity": "warning", "behavior": "transient" });
    let dismissable = serde_json::json!({ "severity": "error", "behavior": "dismissable" });

    // load-snv-data: no patient (client error).
    let load = fake_host::load_patients(plugin.as_ref(), "user-a", "session-1", &[]).expect_err("no patient");
    assert_eq!(hint(&load), warning);
    // filter-snv-data and get-snv-table: nothing cached for the session.
    let filter = fake_host::filter(plugin.as_ref(), "user-a", "empty-session").expect_err("nothing cached");
    assert_eq!(hint(&filter), warning);
    let table = fake_host::get_table(plugin.as_ref(), "user-a", "empty-session", None).expect_err("nothing cached");
    assert_eq!(hint(&table), warning);
    // get-snv-state: the session holds data of another user.
    let state = fake_host::call(
        plugin.as_ref(),
        fake_host::request("get-snv-state", PluginHttpMethod::Get, "/getSnvState", Vec::new(), "user-b", "session-1"),
    ).expect_err("owner mismatch");
    assert_eq!(state.code, "variant_filter_owner_mismatch");
    assert_eq!(hint(&state), dismissable);
}

#[test]
fn a_configuration_error_is_permanent_at_the_endpoint() {
    let plugin = fake_host::plugin_with_fake_database_and_config(None);

    let error = fake_host::load(plugin.as_ref(), "user-a", "session-1").expect_err("configuration is invalid");

    assert_eq!(error.code, "variant_filter_configuration_invalid");
    assert_eq!(hint(&error), serde_json::json!({ "severity": "error", "behavior": "permanent" }));
}

#[test]
fn an_unknown_endpoint_carries_display_handling() {
    let plugin = fake_host::plugin_with_fake_database();
    let unknown = fake_host::call(
        plugin.as_ref(),
        fake_host::request("no-such-endpoint", PluginHttpMethod::Get, "/x", Vec::new(), "user-1", "session-1"),
    ).expect_err("unknown endpoint");
    assert_eq!(hint(&unknown), serde_json::json!({ "severity": "error", "behavior": "dismissable" }));
}
