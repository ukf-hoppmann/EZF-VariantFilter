//! Checks lifecycle, manifest and instance state of the plugin through `IPlugin`: the manifest
//! it publishes and how session close, clone and unload affect the data of a session.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ call, filter, get_table, load, plugin_with_fake_database, request };
use PluginContracts::{
    ApiContract::{
        PluginCancellation,
        PluginEndpointAuthorization,
        PluginHttpMethod,
        PluginSessionContext,
    },
};
use VariantFilter::Domain::SnvFilter::FilterSettings;

#[test]
fn manifest_exports_only_the_public_snv_routes() {
    let plugin = plugin_with_fake_database();
    let manifest = plugin.manifest();

    assert_eq!(manifest.endpoints.len(), 6);
    assert!(!manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvCache"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvTable"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvState"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvColumns"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getPatientAnalyses"));
    assert!(manifest.endpoints.iter().all(|endpoint|
        endpoint.authorization == PluginEndpointAuthorization::AuthenticatedOnly
    ));
    let load_endpoint = manifest.endpoints
        .iter()
        .find(|endpoint| endpoint.path == "/loadSnvData")
        .expect("load endpoint is missing");

    let filter_endpoint = manifest.endpoints
        .iter()
        .find(|endpoint| endpoint.path == "/filterSnvData")
        .expect("filter endpoint is missing");
    let filter_request_body = filter_endpoint.request_body
        .as_ref()
        .expect("filter request body is missing");
    let filter_example = filter_request_body.example
        .as_ref()
        .expect("filter request example is missing");
    let parsed_filter_settings: FilterSettings = serde_json
        ::from_value(filter_example.clone())
        .expect("filter request example does not match FilterSettings");
    assert_eq!(parsed_filter_settings.custom_filters.len(), 0);

    let request_body = load_endpoint.request_body.as_ref().expect("request body is missing");
    let example = request_body.example.as_ref().expect("request example is missing");
    let selections = example
        .get("selections")
        .and_then(serde_json::Value::as_array)
        .expect("load example has no selections list");
    assert_eq!(selections.len(), 2);
    assert!(selections.iter().all(|pair| pair["patient_id"].is_string() && pair["analysis_id"].is_string()));
    assert!(example.get("patient_ids").is_none());
    assert!(
        manifest.endpoints
            .iter()
            .all(|endpoint| !endpoint.id.to_ascii_lowercase().contains("clear"))
    );
}

#[test]
fn the_load_example_of_the_manifest_is_accepted_by_the_load_endpoint() {
    let plugin = plugin_with_fake_database();
    let manifest = plugin.manifest();
    let load_endpoint = manifest.endpoints
        .iter()
        .find(|endpoint| endpoint.path == "/loadSnvData")
        .expect("load endpoint is missing");
    let example = load_endpoint.request_body
        .as_ref()
        .and_then(|body| body.example.as_ref())
        .expect("load request example is missing");
    let body = serde_json::to_vec(example).expect("example serializes");

    let result = call(
        &*plugin,
        request(&load_endpoint.id, PluginHttpMethod::Post, &load_endpoint.path, body, "user", "session")
    );

    // A failed load (the fixture holds other patients) is fine; a rejection as an invalid
    // request is not.
    if let Err(error) = result {
        assert_ne!(
            (error.status, error.code.as_str()),
            (400, "invalid_snv_request"),
            "the load example was rejected as an invalid request"
        );
    }
}

fn assert_not_loaded(
    result: Result<PluginContracts::ApiContract::PluginEndpointResponse, PluginContracts::ApiContract::PluginEndpointError>
) {
    let error = result.expect_err("the session must have no data");
    assert_eq!((error.status, error.code.as_str()), (404, "snv_cache_not_found"));
}

/// Loads and filters for `session`, so that both caches of the instance hold data.
fn load_and_filter(plugin: &dyn PluginContracts::IPlugin::IPlugin, session: &str) {
    assert_eq!(load(plugin, "user", session).expect("load succeeds").status, 200);
    assert_eq!(filter(plugin, "user", session).expect("filter succeeds").status, 200);
    assert_eq!(get_table(plugin, "user", session, None).expect("table succeeds").status, 200);
}

#[test]
fn plugin_instances_keep_both_caches_independent_and_close_only_their_session() {
    let first = plugin_with_fake_database();
    let second = plugin_with_fake_database();
    let session = "same-session-id";
    load_and_filter(&*first, session);
    load_and_filter(&*second, session);

    first
        .on_session_closed(&PluginSessionContext::new(session), &PluginCancellation::uncancelled())
        .expect("closing the session succeeds");

    // Raw data and filtered result of the closed session are both gone ...
    assert_not_loaded(filter(&*first, "user", session));
    assert_not_loaded(get_table(&*first, "user", session, None));
    // ... while the other instance still answers for the same session id.
    assert_eq!(filter(&*second, "user", session).expect("still loaded").status, 200);
    assert_eq!(get_table(&*second, "user", session, None).expect("still filtered").status, 200);
}

#[test]
fn plugin_clone_starts_with_empty_instance_caches() {
    let plugin = plugin_with_fake_database();
    load_and_filter(&*plugin, "clone-source");

    let cloned = plugin.to_box();

    assert_not_loaded(filter(&*cloned, "user", "clone-source"));
    assert_not_loaded(get_table(&*cloned, "user", "clone-source", None));
    assert_eq!(filter(&*plugin, "user", "clone-source").expect("original keeps its data").status, 200);
}

#[test]
fn unload_clears_both_instance_caches() {
    let mut plugin = plugin_with_fake_database();
    load_and_filter(&*plugin, "unload-session");

    assert!(plugin.on_unload(&PluginCancellation::uncancelled()));

    assert_not_loaded(filter(&*plugin, "user", "unload-session"));
    assert_not_loaded(get_table(&*plugin, "user", "unload-session", None));
}

#[test]
fn manifest_uses_endpoint_local_services_without_protocol_functions() {
    let plugin = VariantFilter::CreatePlugin();
    let manifest = plugin.manifest();

    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/loadSnvData"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvTable"));
    assert!(!manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvCache"));
}

#[test]
fn plugin_lifecycle_has_no_protocol_operation() {
    let mut plugin = VariantFilter::CreatePlugin();
    assert_eq!(plugin.name(), "VariantFilter");
    assert!(!plugin.isLoaded());
    assert!(plugin.on_load());
    assert!(plugin.to_box().isLoaded());

    assert!(plugin.on_unload(&PluginCancellation::uncancelled()));
    assert!(!plugin.isLoaded());
}

#[test]
fn session_close_rejects_an_empty_opaque_identifier() {
    let plugin = VariantFilter::CreatePlugin();

    let error = plugin
        .on_session_closed(&PluginSessionContext::new("   "), &PluginCancellation::uncancelled())
        .unwrap_err();

    assert_eq!(error.code, "variant_filter_session_id_missing");
}
