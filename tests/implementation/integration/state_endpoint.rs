//! Checks `GET /getSnvState` (`STORY-007`): what the session holds, through the real load and
//! filter paths with a fake host database. The loading flag and the expiry of the cache are
//! covered in `tests/implementation/unit/state_cache.rs`.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ PATIENT, filter, filter_with, get_state, load, plugin_with_fake_database };
use serde_json::json;

const SESSION: &str = "session-state";
const USER: &str = "user-a";

#[test]
fn nothing_loaded_is_status_none_with_loading_false_and_no_other_field() {
    let plugin = plugin_with_fake_database();

    let state = get_state(&*plugin, USER, "empty-session").expect("200");

    assert_eq!(state, json!({ "status": "none", "loading": false }));
}

#[test]
fn a_load_without_filter_reports_the_load_and_a_null_filter() {
    let plugin = plugin_with_fake_database();
    let loaded: serde_json::Value = serde_json
        ::from_slice(&load(&*plugin, USER, SESSION).expect("load").body)
        .expect("json");

    let state = get_state(&*plugin, USER, SESSION).expect("200");

    // The load response has no `status`; the state endpoint keeps its own (`none` / `loaded`).
    assert!(loaded.get("status").is_none());
    assert!(loaded["load_id"].is_string() && loaded["generation"].is_u64());
    assert_eq!(state["status"], "loaded");
    assert_eq!(state["loading"], false);
    for key in ["load_id", "generation", "patients", "variant_count", "annotation_names", "warnings"] {
        assert_eq!(state[key], loaded[key], "{key} equals the load response");
    }
    assert_eq!(state["patients"][0]["patient_id"], PATIENT.to_string());
    for key in ["analysis_id", "primary_hospital_id", "first_name", "last_name"] {
        assert!(state["patients"][0][key].is_string(), "{key} is shown with the patient");
    }
    assert!(state["loaded_at"].as_str().is_some_and(|at| at.ends_with('Z')));
    assert!(state["filter"].is_null());
}

#[test]
fn a_filter_run_adds_the_applied_settings_and_the_kept_count() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("load");
    filter(&*plugin, USER, SESSION).expect("filter");

    let state = get_state(&*plugin, USER, SESSION).expect("200");

    assert_eq!(state["filter"]["settings"]["index_uuid"], PATIENT.to_string());
    assert!(state["filter"]["kept_variant_count"].is_u64());
    assert!(state["filter"]["applied_at"].as_str().is_some_and(|at| at.ends_with('Z')));
}

#[test]
fn a_new_load_resets_the_filter() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("load");
    filter(&*plugin, USER, SESSION).expect("filter");
    let before = get_state(&*plugin, USER, SESSION).expect("200");

    load(&*plugin, USER, SESSION).expect("second load");
    let after = get_state(&*plugin, USER, SESSION).expect("200");

    assert!(after["filter"].is_null());
    assert_eq!(after["generation"].as_u64(), before["generation"].as_u64().map(|g| g + 1));
}

#[test]
fn a_failed_filter_run_leaves_the_applied_filter_unchanged() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("load");
    filter(&*plugin, USER, SESSION).expect("filter");
    let before = get_state(&*plugin, USER, SESSION).expect("200");

    let bad = json!({ "index_uuid": "00000000-0000-0000-0000-0000000f423f" });
    filter_with(&*plugin, USER, SESSION, &bad).expect_err("unknown index patient is refused");
    let after = get_state(&*plugin, USER, SESSION).expect("200");

    assert_eq!(after["filter"], before["filter"]);
    assert!(!after["filter"].is_null());
}

#[test]
fn the_state_of_another_user_is_forbidden_without_data_in_the_details() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, USER, SESSION).expect("load");

    let error = get_state(&*plugin, "user-b", SESSION).expect_err("must be refused");

    assert_eq!((error.status, error.code.as_str()), (403, "variant_filter_owner_mismatch"));
    assert!(!format!("{error:?}").contains(&PATIENT.to_string()));
}
