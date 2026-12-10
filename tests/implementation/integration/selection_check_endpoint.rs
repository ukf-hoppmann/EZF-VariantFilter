//! `POST /loadSnvData` checks the chosen pairs with their own query before it loads anything
//! (`TASK-050`): the check binds the pairs, a refused selection answers 400 with the right code
//! and leaves the dataset that was loaded before, and the demo source refuses a foreign analysis.
//! Only the host database is replaced (`tests/helpers/fake_host.rs`).

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::*;
use PluginContracts::DatabaseContracts::{ DatabaseRequest, DatabaseValue };
use serde_json::{ json, Value };
use uuid::Uuid;

const USER: &str = "user-check";
const SESSION: &str = "session-check";
const DEMO_CONFIG: &str =
    r#"{"annotations": {"patient_specific": ["zygosity", "t_*", "n_*"]}, "data_source": {"mode": "demo"}}"#;

fn verdict(patient: Uuid, analysis: Uuid, belongs: bool, snv: bool) -> Value {
    json!({ "patient_id": patient, "analysis_id": analysis, "belongs_to_patient": belongs, "has_snv_data": snv })
}

fn error_of(result: Result<PluginContracts::ApiContract::PluginEndpointResponse, PluginContracts::ApiContract::PluginEndpointError>) -> (u16, String, String) {
    let error = result.expect_err("the load must be refused");
    (error.status, error.code.clone(), error.detailed_message.clone().unwrap_or_default())
}

fn query_of(request: &DatabaseRequest) -> (&str, Value) {
    let DatabaseRequest::Query(query) = request else { panic!("a query was expected") };
    let DatabaseValue::Text(text) = &query.parameters[0].value else { panic!("a text parameter was expected") };
    (query.statement.as_str(), serde_json::from_str(text).expect("the parameter is JSON"))
}

#[test]
fn the_check_runs_first_and_binds_the_chosen_pairs_then_the_load_runs() {
    let plugin = plugin_with_fake_database();

    load(&*plugin, USER, SESSION).expect("a good pair loads");

    let requests = database_requests();
    assert_eq!(requests.len(), 2, "one check query and one load query");
    let (check_sql, check_pairs) = query_of(&requests[0]);
    let (load_sql, load_pairs) = query_of(&requests[1]);
    assert_eq!(check_sql, include_str!("../../../sql/snv_selection_check.sql"));
    assert_eq!(load_sql, include_str!("../../../sql/snv_loaded.sql"));
    let expected = json!([{ "patient_id": PATIENT, "analysis_id": ANALYSIS }]);
    assert_eq!(check_pairs, expected);
    assert_eq!(load_pairs, expected);
}

#[test]
fn an_analysis_of_another_patient_is_a_400_and_the_load_query_never_runs() {
    let plugin = plugin_with_fake_database();
    set_fake_check(json!([verdict(PATIENT, ANALYSIS, false, true)]).to_string());

    let (status, code, detail) = error_of(load(&*plugin, USER, SESSION));

    assert_eq!((status, code.as_str()), (400, "analysis_not_of_patient"));
    assert!(detail.contains(&PATIENT.to_string()) && detail.contains(&ANALYSIS.to_string()), "{detail}");
    assert_eq!(database_requests().len(), 1, "only the check query ran");
}

#[test]
fn an_analysis_without_snv_data_is_a_400() {
    let plugin = plugin_with_fake_database();
    set_fake_check(json!([verdict(PATIENT, ANALYSIS, true, false)]).to_string());

    let (status, code, _) = error_of(load(&*plugin, USER, SESSION));

    assert_eq!((status, code.as_str()), (400, "analysis_without_snv_data"));
    assert_eq!(database_requests().len(), 1);
}

#[test]
fn a_foreign_analysis_wins_when_a_request_has_both_faults() {
    let plugin = plugin_with_fake_database();
    let (second, second_analysis) = (Uuid::from_u128(2), Uuid::from_u128(22));
    set_fake_check(json!([
        verdict(PATIENT, ANALYSIS, true, false),
        verdict(second, second_analysis, false, false),
    ]).to_string());

    let (status, code, detail) = error_of(load_selections(&*plugin, USER, SESSION, &[(PATIENT, ANALYSIS), (second, second_analysis)]));

    assert_eq!((status, code.as_str()), (400, "analysis_not_of_patient"));
    assert!(detail.contains(&second_analysis.to_string()) && !detail.contains(&ANALYSIS.to_string()), "{detail}");
}

#[test]
fn a_refused_selection_keeps_the_dataset_that_was_loaded_before() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("first load");
    let before = get_state(&*plugin, USER, SESSION).expect("state");
    assert_eq!(before["status"], "loaded");

    set_fake_check(json!([verdict(PATIENT, ANALYSIS, false, false)]).to_string());
    let (status, code, _) = error_of(load(&*plugin, USER, SESSION));

    assert_eq!((status, code.as_str()), (400, "analysis_not_of_patient"));
    assert_eq!(get_state(&*plugin, USER, SESSION).expect("state"), before);
}

#[test]
fn a_check_answer_that_misses_the_pair_is_an_internal_failure() {
    let plugin = plugin_with_fake_database();
    set_fake_check("[]".to_owned());

    let (status, code, _) = error_of(load(&*plugin, USER, SESSION));

    assert_eq!((status, code.as_str()), (500, "variant_filter_load_failed"));
    assert_eq!(database_requests().len(), 1);
}

#[test]
fn an_unreadable_check_answer_is_an_internal_failure() {
    let plugin = plugin_with_fake_database();
    set_fake_check("this is not json".to_owned());

    let (status, code, _) = error_of(load(&*plugin, USER, SESSION));

    assert_eq!((status, code.as_str()), (500, "variant_filter_load_failed"));
}

#[test]
fn the_demo_source_refuses_an_analysis_that_its_list_did_not_offer() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let patient = Uuid::from_u128(101);

    let (status, code, detail) = error_of(load_selections(&*plugin, USER, SESSION, &[(patient, Uuid::from_u128(5))]));

    assert_eq!((status, code.as_str()), (400, "analysis_not_of_patient"));
    assert!(detail.contains(&patient.to_string()), "{detail}");
    assert!(database_requests().is_empty(), "the demo source reads nothing from the database");
    assert_eq!(get_state(&*plugin, USER, SESSION).expect("state")["status"], "none");
}
