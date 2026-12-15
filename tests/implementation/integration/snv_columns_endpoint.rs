//! `GET /getSnvColumns` end to end (`TASK-052`): the definition of a loaded family, its load
//! generation, and the errors. Only the host's database function is replaced.

#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../functional/filters/family_dataset.rs"]
mod family_dataset;
#[allow(dead_code)]
#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use family_dataset::{ build_family, family_payload };
use fake_host::{ filter_with, get_columns, get_table, load_patients, plugin_with_fake_database, set_fake_payload };
use serde_json::Value;

const USER: &str = "user-a";
const SESSION: &str = "session-columns";

fn columns_of(plugin: &dyn PluginContracts::IPlugin::IPlugin, user: &str, session: &str) -> Value {
    let response = get_columns(plugin, user, session).expect("200");
    assert_eq!(response.status, 200);
    serde_json::from_slice(&response.body).expect("JSON")
}

fn loaded() -> (Box<dyn PluginContracts::IPlugin::IPlugin>, family_dataset::Family, Value) {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    let response = load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load");
    let load: Value = serde_json::from_slice(&response.body).expect("JSON");
    (plugin, family, load)
}

#[test]
fn the_columns_carry_the_load_generation_and_the_family_columns() {
    let (plugin, family, load) = loaded();

    let body = columns_of(&*plugin, USER, SESSION);

    assert_eq!(body["generation"], load["generation"]);
    let columns = body["columns"].as_array().expect("columns");
    let path = |column: &Value| column["path"].as_array().expect("path").iter().map(|part| part.as_str().expect("text").to_owned()).collect::<Vec<_>>();
    let paths: Vec<Vec<String>> = columns.iter().map(path).collect();
    assert_eq!(&paths[0], &["variant", "chromosome"]);
    assert!(paths.contains(&vec!["general".to_owned(), "hugo_symbol".to_owned()]));
    for patient in [family.index, family.father, family.mother] {
        for name in ["zygosity", "t_alt_count"] {
            assert!(paths.contains(&vec!["specific".to_owned(), patient.to_string(), name.to_owned()]), "{patient} {name}");
        }
    }
    let unique: std::collections::BTreeSet<_> = paths.iter().collect();
    assert_eq!(unique.len(), paths.len(), "paths are unique");
    let zygosity = columns.iter().find(|column| column["label"] == "zygosity").expect("zygosity");
    assert_eq!(zygosity["type"], "enum");
    assert_eq!(zygosity["values"], serde_json::json!(["het", "hom", "loh", "unk"]));
    let depth = columns.iter().find(|column| column["label"] == "t_alt_count").expect("t_alt_count");
    assert_eq!(depth["type"], "number");
}

#[test]
fn a_filter_run_and_table_requests_leave_the_columns_and_the_generation_unchanged() {
    let (plugin, family, _) = loaded();
    let before = columns_of(&*plugin, USER, SESSION);

    let settings = serde_json::to_value(VariantFilter::Domain::SnvFilter::FilterSettings { index_uuid: family.index, ..Default::default() }).expect("settings");
    filter_with(&*plugin, USER, SESSION, &settings).expect("filter");
    get_table(&*plugin, USER, SESSION, None).expect("table");

    assert_eq!(columns_of(&*plugin, USER, SESSION), before);
}

#[test]
fn a_new_load_raises_the_generation() {
    let (plugin, family, _) = loaded();
    let first = columns_of(&*plugin, USER, SESSION);

    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("second load");
    let second = columns_of(&*plugin, USER, SESSION);

    assert_eq!(second["generation"].as_u64(), first["generation"].as_u64().map(|generation| generation + 1));
    assert_eq!(second["columns"], first["columns"]);
}

#[test]
fn nothing_loaded_is_404_and_another_users_session_is_403() {
    let plugin = plugin_with_fake_database();
    let error = get_columns(&*plugin, USER, "empty-session").expect_err("nothing cached");
    assert_eq!((error.status, error.code.as_str()), (404, "snv_cache_not_found"));

    let (plugin, _, _) = loaded();
    let error = get_columns(&*plugin, "user-b", SESSION).expect_err("another owner");
    assert_eq!((error.status, error.code.as_str()), (403, "variant_filter_owner_mismatch"));
}

#[test]
fn the_endpoint_is_declared_in_the_manifest() {
    let plugin = plugin_with_fake_database();
    let manifest = plugin.manifest();
    let endpoint = manifest.endpoints.iter().find(|endpoint| endpoint.path == "/getSnvColumns").expect("declared");
    assert_eq!(endpoint.id, "get-snv-columns");
}
