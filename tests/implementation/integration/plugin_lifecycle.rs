//! Plugin lifecycle through `IPlugin`: manifest and instance state of the plugin.
use serde::Deserialize;
use uuid::Uuid;
use VariantFilter::Domain::SnvFilter::FilterSettings;

/// Body of `POST /loadSnvData` as the manifest example shows it.
#[derive(Deserialize)]
struct LoadRequest {
    patient_ids: Vec<Uuid>,
}

#[test]
fn manifest_exports_only_the_public_snv_routes() {
    let manifest = VariantFilter::CreatePlugin().manifest();

    assert_eq!(manifest.endpoints.len(), 3);
    assert!(!manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvCache"));
    assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvTable"));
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
    let parsed: LoadRequest = serde_json
        ::from_value(example.clone())
        .expect("request example does not match the load request shape");
    assert_eq!(parsed.patient_ids.len(), 2);
    assert!(
        manifest.endpoints
            .iter()
            .all(|endpoint| !endpoint.id.to_ascii_lowercase().contains("clear"))
    );
}
