//! `data_source.mode = "demo"`: a load returns generated demo data and reads nothing from the
//! database, so the UI can be built without data in the database.
#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::*;
use serde_json::{ json, Value };
use uuid::Uuid;

const DEMO_CONFIG: &str =
    r#"{"annotations": {"patient_specific": ["zygosity", "t_*", "n_*"]}, "data_source": {"mode": "demo"}}"#;

fn body(response: PluginContractsResponse) -> Value {
    serde_json::from_slice(&response.body).expect("the body is JSON")
}
type PluginContractsResponse = PluginContracts::ApiContract::PluginEndpointResponse;

/// The analysis the demo list offers for a patient (`GET /getPatientAnalyses`).
fn offered_analysis(plugin: &dyn PluginContracts::IPlugin::IPlugin, patient: Uuid) -> Uuid {
    let query = format!("patient_id={patient}");
    let list = body(get_patient_analyses(plugin, "u", "s", Some(&query)).expect("analyses"));
    list["analyses"][0]["analysis_id"].as_str().and_then(|id| id.parse().ok()).expect("offered analysis")
}

/// Loads the analyses the demo list offers for the patients, as the UI does.
fn load_offered(plugin: &dyn PluginContracts::IPlugin::IPlugin, patients: &[Uuid]) -> Result<PluginContractsResponse, PluginContracts::ApiContract::PluginEndpointError> {
    let pairs: Vec<(Uuid, Uuid)> = patients.iter().map(|p| (*p, offered_analysis(plugin, *p))).collect();
    load_selections(plugin, "u", "s", &pairs)
}

#[test]
fn a_demo_load_publishes_variants_without_a_database_request() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let patients = [Uuid::from_u128(101), Uuid::from_u128(102), Uuid::from_u128(103)];
    let loaded = body(load_offered(plugin.as_ref(), &patients).expect("demo load"));
    assert!(loaded.get("status").is_none());
    assert_eq!(loaded["variant_count"], 300);
    assert_eq!(loaded["patients"].as_array().map(Vec::len), Some(3));
    assert!(last_database_request().is_none(), "the demo source must not query the database");
}

#[test]
fn demo_data_can_be_filtered_and_paged() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let patients = [Uuid::from_u128(101), Uuid::from_u128(102), Uuid::from_u128(103)];
    load_offered(plugin.as_ref(), &patients).expect("demo load");
    let settings = serde_json::to_value(VariantFilter::Domain::SnvFilter::FilterSettings {
        index_uuid: patients[0],
        ..Default::default()
    }).expect("settings serialize");
    let filtered = filter_with(plugin.as_ref(), "u", "s", &settings).expect("filter");
    assert_eq!(filtered.status, 200);
    let table = get_table(plugin.as_ref(), "u", "s", None).expect("table");
    assert_eq!(table.status, 200);
    let state = get_state(plugin.as_ref(), "u", "s").expect("state");
    assert_eq!(state["patients"].as_array().map(Vec::len), Some(3));
}

#[test]
fn without_the_setting_the_database_is_used() {
    let plugin = plugin_with_fake_database();
    load(plugin.as_ref(), "u", "s").expect("database load");
    assert!(last_database_request().is_some());
}

#[test]
fn the_demo_dataset_has_the_gnomad_and_clinvar_annotations() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let loaded = body(load_offered(plugin.as_ref(), &[Uuid::from_u128(101)]).expect("demo load"));
    let names: Vec<&str> = loaded["annotation_names"].as_array().expect("names")
        .iter().filter_map(Value::as_str).collect();
    for name in ["gnomad_af", "gnomad_hom_count", "clinvar_significance", "clinvar_review_status"] {
        assert!(names.contains(&name), "{name} is missing in {names:?}");
    }
}

#[test]
fn the_analysis_offered_by_the_list_is_the_one_that_is_loaded() {
    let plugin = plugin_with_fake_database_and_config(Some(DEMO_CONFIG));
    let patients = [Uuid::from_u128(101), Uuid::from_u128(102)];
    let pairs: Vec<(Uuid, Uuid)> = patients.iter().map(|p| (*p, offered_analysis(plugin.as_ref(), *p))).collect();

    let loaded = body(load_selections(plugin.as_ref(), "u", "s", &pairs).expect("demo load"));

    for (position, (patient, analysis)) in pairs.iter().enumerate() {
        assert_eq!(loaded["patients"][position]["patient_id"], json!(patient));
        assert_eq!(loaded["patients"][position]["analysis_id"], json!(analysis));
    }
    let state = get_state(plugin.as_ref(), "u", "s").expect("state");
    assert_eq!(state["patients"][0]["analysis_id"], json!(pairs[0].1));
    // The table reads the loaded dataset (the whole demo flow: offer, load, state, table).
    let table = get_table(plugin.as_ref(), "u", "s", None).expect("table");
    assert_eq!(table.status, 200);
}
