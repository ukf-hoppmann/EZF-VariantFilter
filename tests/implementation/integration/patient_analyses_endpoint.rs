//! `GET /getPatientAnalyses` through the fake host: manifest, answer, order, client and
//! internal errors, the database request, cancellation, and independence of the session cache.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::*;
use PluginContracts::{
    ApiContract::{ PluginCancellation, PluginHttpMethod },
    DatabaseContracts::{ DatabaseParameter, DatabaseRequest, DatabaseType, DatabaseValue, ResultColumn },
    PluginAbi::PluginCancellationV2,
};
use serde_json::{ Value, json };
use uuid::Uuid;

const DEMO_CONFIG: &str =
    r#"{"annotations": {"patient_specific": ["zygosity", "t_*", "n_*"]}, "data_source": {"mode": "demo"}}"#;

fn query(patient: Uuid) -> String {
    format!("patient_id={patient}")
}

fn body(response: PluginContracts::ApiContract::PluginEndpointResponse) -> Value {
    serde_json::from_slice(&response.body).expect("the body is JSON")
}

fn payload(analyses: Value) -> String {
    analyses.to_string()
}

#[test]
fn the_manifest_declares_the_endpoint() {
    let plugin = plugin_with_fake_database();
    let manifest = serde_json::to_value(plugin.manifest()).expect("manifest serializes");
    let text = manifest.to_string();
    assert!(text.contains("get-patient-analyses"), "{text}");
    assert!(text.contains("/getPatientAnalyses"), "{text}");
    assert!(text.contains("patient_id=<uuid>"), "{text}");
}

#[test]
fn a_valid_call_answers_200_with_the_analyses_newest_first() {
    let plugin = plugin_with_fake_database();
    let patient = Uuid::from_u128(42);
    set_fake_payload(payload(json!([
        { "analysis_id": Uuid::from_u128(1), "created_at": "2026-01-01T00:00:00", "start_of_analysis": null,
          "date_of_report": null, "pipeline": null, "reference_genome": null, "samples": [], "has_snv_data": false },
        { "analysis_id": Uuid::from_u128(2), "created_at": "2026-02-01T00:00:00", "start_of_analysis": "2026-01-30T00:00:00",
          "date_of_report": null, "pipeline": { "name": "p", "version": "1" }, "reference_genome": { "name": "GRCh38" },
          "samples": [{ "sample_id": "S1", "sample_type": "DNA", "tissue_type": "blood", "tumor_cell_content": 60 }],
          "has_snv_data": true }
    ])));

    let response = get_patient_analyses(&*plugin, "user", "session", Some(&query(patient))).expect("answers");

    assert_eq!(response.status, 200);
    let answer = body(response);
    assert_eq!(answer["patient_id"], json!(patient));
    let analyses = answer["analyses"].as_array().expect("a list");
    assert_eq!(analyses.len(), 2);
    assert_eq!(analyses[0]["analysis_id"], json!(Uuid::from_u128(2)));
    assert_eq!(analyses[0]["pipeline"]["version"], "1");
    assert_eq!(analyses[0]["samples"][0]["tumor_cell_content"], 60.0);
    assert_eq!(analyses[1]["pipeline"], Value::Null);
    assert_eq!(analyses[1]["has_snv_data"], false);
}

#[test]
fn a_patient_without_analyses_gets_an_empty_list() {
    let plugin = plugin_with_fake_database();
    set_fake_payload("[]".to_owned());
    let response = get_patient_analyses(&*plugin, "user", "session", Some(&query(Uuid::from_u128(1)))).expect("answers");
    assert_eq!(response.status, 200);
    assert_eq!(body(response)["analyses"], json!([]));
}

#[test]
fn a_missing_empty_or_invalid_patient_id_is_a_client_error() {
    let plugin = plugin_with_fake_database();
    for raw_query in [None, Some(""), Some("patient_id="), Some("patient_id=not-a-uuid"), Some("other=1")] {
        let error = get_patient_analyses(&*plugin, "user", "session", raw_query).expect_err("rejected");
        assert_eq!((error.status, error.code.as_str()), (400, "invalid_patient_id"), "{raw_query:?}");
    }
    assert!(last_database_request().is_none(), "no database request for an invalid id");
}

#[test]
fn an_unreadable_result_is_an_internal_error() {
    let plugin = plugin_with_fake_database();
    set_fake_payload("this is not json".to_owned());
    let error = get_patient_analyses(&*plugin, "user", "session", Some(&query(Uuid::from_u128(1)))).expect_err("fails");
    assert_eq!((error.status, error.code.as_str()), (500, "variant_filter_analysis_list_failed"));
    assert_eq!(error.user_message, "The analyses of the patient could not be read");
}

#[test]
fn a_plugin_without_database_answers_the_analysis_list_error() {
    let plugin = plugin_without_database();
    let error = get_patient_analyses(&*plugin, "user", "session", Some(&query(Uuid::from_u128(1)))).expect_err("fails");
    assert_eq!((error.status, error.code.as_str()), (500, "variant_filter_analysis_list_failed"));
}

#[test]
fn the_database_request_uses_the_sql_file_and_binds_the_patient_id() {
    let plugin = plugin_with_fake_database();
    let patient = Uuid::from_u128(7);
    set_fake_payload("[]".to_owned());

    get_patient_analyses(&*plugin, "user", "session", Some(&query(patient))).expect("answers");

    let DatabaseRequest::Query(sent) = last_database_request().expect("the plugin queried the host")
    else {
        panic!("a query is expected");
    };
    assert_eq!(sent.statement, include_str!("../../../sql/patient_analyses.sql"));
    assert_eq!(sent.parameters, vec![DatabaseParameter::new(DatabaseValue::Text(patient.to_string()))]);
    assert_eq!(sent.columns, vec![ResultColumn::new("payload", DatabaseType::Text)]);
}

unsafe extern "C" fn always_cancelled(_context: *const std::ffi::c_void) -> bool {
    true
}

#[test]
fn a_cancelled_call_answers_499_without_a_database_request() {
    let plugin = plugin_with_fake_database();
    let cancellation = PluginCancellation::from_abi(PluginCancellationV2 {
        context: std::ptr::null(),
        is_cancelled: always_cancelled,
    });
    let mut cancelled = request("get-patient-analyses", PluginHttpMethod::Get, "/getPatientAnalyses", Vec::new(), "user", "session");
    cancelled.raw_query = Some(query(Uuid::from_u128(1)));
    // Another test on this thread may have left a request; the fake host keeps it per thread.
    let before = last_database_request();

    let error = plugin.handle_endpoint(cancelled, &cancellation).expect_err("cancelled");

    assert_eq!((error.status, error.code.as_str()), (499, "plugin_cancelled"));
    assert_eq!(last_database_request(), before, "no database request after a cancellation");
}

#[test]
fn the_call_leaves_the_loaded_state_unchanged() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, "user", "session").expect("load");
    let before = get_state(&*plugin, "user", "session").expect("state");
    set_fake_payload("[]".to_owned());

    get_patient_analyses(&*plugin, "user", "session", Some(&query(PATIENT))).expect("answers");

    assert_eq!(get_state(&*plugin, "user", "session").expect("state"), before);
}

#[test]
fn demo_mode_lists_one_analysis_derived_from_the_patient() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let first = Uuid::from_u128(101);
    let second = Uuid::from_u128(202);

    let answer = body(get_patient_analyses(&*plugin, "u", "s", Some(&query(first))).expect("demo"));
    let again = body(get_patient_analyses(&*plugin, "u", "s", Some(&query(first))).expect("demo"));
    let other = body(get_patient_analyses(&*plugin, "u", "s", Some(&query(second))).expect("demo"));

    assert_eq!(answer, again, "deterministic");
    let analyses = answer["analyses"].as_array().expect("a list");
    assert_eq!(analyses.len(), 1);
    assert_eq!(analyses[0]["has_snv_data"], true);
    let id_of = |value: &Value| -> u128 {
        value["analyses"][0]["analysis_id"].as_str().and_then(|s| s.parse::<Uuid>().ok()).expect("a uuid").as_u128()
    };
    // The id is the patient id XOR a fixed constant: the constant cancels between two patients.
    assert_eq!(id_of(&answer) ^ id_of(&other), first.as_u128() ^ second.as_u128());
    assert_ne!(id_of(&answer), first.as_u128());
}
