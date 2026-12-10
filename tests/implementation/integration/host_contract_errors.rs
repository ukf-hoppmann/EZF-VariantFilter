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
