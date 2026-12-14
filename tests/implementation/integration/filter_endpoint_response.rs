//! The response of `POST /filterSnvData` reports the outcome only: `source`, `kept_variant_count`,
//! and `generation`. It carries no data records; the rows come from `GET /getSnvTable`.

#[allow(dead_code)]
#[path = "../../functional/filters/family_dataset.rs"]
mod family_dataset;
#[allow(dead_code)]
#[path = "../../helpers/fake_host.rs"]
mod fake_host;
#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;

use family_dataset::{ build_family, family_payload };
use fake_host::{ filter_with, load_patients, plugin_with_fake_database, set_fake_payload };
use serde_json::Value;
use VariantFilter::{ Application::filter_engine::run_filter, Domain::SnvFilter::FilterSettings };

const SESSION: &str = "session-filter-response";
const USER: &str = "user-a";

fn settings(family: &family_dataset::Family) -> FilterSettings {
    let mut settings = FilterSettings { index_uuid: family.index, ..Default::default() };
    settings.complex_filter_parameter.paternal_uuid = Some(family.father);
    settings.complex_filter_parameter.maternal_uuid = Some(family.mother);
    settings.complex_filter_parameter.check_for_denovo = true;
    settings
}

#[test]
fn the_answer_reports_source_count_and_generation_and_carries_no_rows() {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load succeeds");

    let settings = settings(&family);
    let expected = run_filter(&family.dataset, &common::build_lookups(&family.dataset), &settings).expect("direct run");
    assert!(expected.kept_variant_count > 1, "the family must have several surviving variants");

    let json = serde_json::to_value(&settings).expect("settings serialize");
    let response = filter_with(&*plugin, USER, SESSION, &json).expect("filter succeeds");
    assert_eq!(response.status, 200);
    let body: Value = serde_json::from_slice(&response.body).expect("JSON");

    let keys: Vec<&str> = body.as_object().expect("an object").keys().map(String::as_str).collect();
    assert_eq!(keys, ["generation", "kept_variant_count", "source"]);
    assert_eq!(body["source"], "filtered");
    assert_eq!(body["kept_variant_count"], expected.kept_variant_count);
    assert_eq!(body["generation"], 1);
}

#[test]
fn the_generation_follows_a_new_load() {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    let json = serde_json::to_value(settings(&family)).expect("settings serialize");

    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load succeeds");
    let first: Value = serde_json::from_slice(&filter_with(&*plugin, USER, SESSION, &json).expect("filter").body).expect("JSON");
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("second load succeeds");
    let second: Value = serde_json::from_slice(&filter_with(&*plugin, USER, SESSION, &json).expect("filter").body).expect("JSON");

    assert_eq!(first["generation"], 1);
    assert_eq!(second["generation"], 2);
}
