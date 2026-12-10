//! Checks that `POST /loadSnvData` reports failures with a status that matches
//! their kind (R-ERR-2): client errors as 4xx, internal failures as 5xx.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use PluginContracts::ApiContract::{
    PluginCancellation, PluginEndpointError, PluginEndpointRequest, PluginHttpMethod, PluginPrincipal,
};
use serde_json::json;

fn load_request(body: serde_json::Value) -> PluginEndpointRequest {
    PluginEndpointRequest {
        request_id: None,
        endpoint_id: "load-snv-data".to_owned(),
        method: PluginHttpMethod::Post,
        raw_path: "/loadSnvData".to_owned(),
        base_path: String::new(),
        raw_query: None,
        content_type: Some("application/json".to_owned()),
        body: serde_json::to_vec(&body).expect("test body serializes"),
        principal: PluginPrincipal {
            user_id: "user-1".to_owned(),
            username: "user".to_owned(),
            given_name: String::new(),
            family_name: String::new(),
            groups: Vec::new(),
            session_id: "session-1".to_owned(),
        },
    }
}

fn pair(patient: u128, analysis: u128) -> serde_json::Value {
    json!({ "patient_id": uuid::Uuid::from_u128(patient), "analysis_id": uuid::Uuid::from_u128(analysis) })
}

fn call(body: serde_json::Value) -> PluginEndpointError {
    // Loaded with a settings file but without a database capability.
    let plugin = fake_host::plugin_without_database();
    plugin
        .handle_endpoint(load_request(body), &PluginCancellation::uncancelled())
        .expect_err("the load must fail in this test")
}

#[test]
fn missing_database_capability_is_an_internal_failure() {
    let error = call(json!({ "selections": [pair(1, 11)] }));

    assert_eq!(error.status, 500);
    assert_eq!(error.code, "variant_filter_load_failed");
}

#[test]
fn empty_patient_list_is_a_client_error() {
    let error = call(json!({ "selections": [] }));

    assert_eq!(error.status, 400);
    assert_eq!(error.code, "missing_patient_ids");
}

#[test]
fn malformed_body_is_a_client_error() {
    let error = call(json!({ "selections": "not a list" }));

    assert_eq!(error.status, 400);
    assert_eq!(error.code, "invalid_snv_request");
}

#[test]
fn duplicate_patient_ids_are_a_client_error() {
    let error = call(json!({ "selections": [pair(1, 11), pair(1, 12)] }));

    assert_eq!(error.status, 400);
    assert_eq!(error.code, "duplicate_patient_ids");
}

#[test]
fn the_former_patient_ids_body_is_an_invalid_request() {
    let error = call(json!({ "patient_ids": ["00000000-0000-0000-0000-000000000001"] }));

    assert_eq!(error.status, 400);
    assert_eq!(error.code, "invalid_snv_request");
}

#[test]
fn a_body_with_patient_ids_next_to_selections_is_an_invalid_request() {
    let error = call(json!({ "selections": [pair(1, 11)], "patient_ids": [] }));

    assert_eq!((error.status, error.code.as_str()), (400, "invalid_snv_request"));
}

#[test]
fn a_pair_without_analysis_id_is_an_invalid_request() {
    let error = call(json!({ "selections": [{ "patient_id": "00000000-0000-0000-0000-000000000001" }] }));

    assert_eq!(error.status, 400);
    assert_eq!(error.code, "invalid_snv_request");
}

#[test]
fn a_pair_with_a_null_or_malformed_analysis_id_is_an_invalid_request() {
    for analysis in [json!(null), json!("not-a-uuid")] {
        let error = call(json!({ "selections": [{ "patient_id": uuid::Uuid::from_u128(1), "analysis_id": analysis }] }));

        assert_eq!((error.status, error.code.as_str()), (400, "invalid_snv_request"));
    }
}

#[test]
fn a_body_without_selections_is_an_invalid_request() {
    let error = call(json!({}));

    assert_eq!((error.status, error.code.as_str()), (400, "invalid_snv_request"));
}
