//! `GET /getSnvTable` end to end through the plugin: load a family, optionally filter it, and read
//! pages with the table query of the UI (`TASK-010`, `TASK-042`). A row is a variant; the source
//! (`loaded` or `filtered`) follows the session state. Only the host's database function is replaced.

#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../functional/filters/family_dataset.rs"]
mod family_dataset;
#[allow(dead_code)]
#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use base64::{ Engine, engine::general_purpose::STANDARD };
use family_dataset::{ Family, build_family, family_payload };
use fake_host::{ filter_with, get_table, load_patients, set_fake_payload, plugin_with_fake_database };
use PluginContracts::{ ApiContract::PluginEndpointError, IPlugin::IPlugin };
use serde_json::{ Value, json };
use std::collections::BTreeSet;
use uuid::Uuid;
use VariantFilter::Domain::SnvFilter::FilterSettings;

const USER: &str = "user-a";
const SESSION: &str = "session-table";

/// A loaded and filtered family (index-only filter: the ten variants of the index).
fn ready() -> (Box<dyn IPlugin>, Family) {
    ready_in(USER, SESSION)
}

fn ready_in(user: &str, session: &str) -> (Box<dyn IPlugin>, Family) {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    load_patients(&*plugin, user, session, &[family.index, family.father, family.mother]).expect("load succeeds");
    filter_index_only(&*plugin, user, session, &family);
    (plugin, family)
}

fn filter_index_only(plugin: &dyn IPlugin, user: &str, session: &str, family: &Family) -> Value {
    let settings = FilterSettings { index_uuid: family.index, ..Default::default() };
    let response = filter_with(plugin, user, session, &serde_json::to_value(settings).expect("settings")).expect("filter succeeds");
    serde_json::from_slice(&response.body).expect("JSON")
}

/// The raw query of a table request as `ezf-ui` builds it: `table=...&filter=<base64 JSON>`.
fn raw_query(properties: Value) -> String {
    let query = json!({ "tablefilterquery": { "type": "object", "properties": properties, "required": [] } });
    format!("table=patients&filter={}", STANDARD.encode(query.to_string()))
}

fn page(plugin: &dyn IPlugin, session: &str, properties: Value) -> Value {
    let response = get_table(plugin, USER, session, Some(&raw_query(properties))).expect("the page is served");
    assert_eq!(response.status, 200);
    serde_json::from_slice(&response.body).expect("JSON")
}

/// The key of the column `name` for the patient `patient` (the test configuration lists
/// `zygosity`, `t_*`, and `n_*` as patient-specific).
fn column(patient: Uuid, name: &str) -> String {
    match name {
        "chromosome" | "start_position" | "end_position" | "reference_allele" | "alt_allele" => format!("variant:{name}"),
        "zygosity" | "t_ref_count" | "t_alt_count" => format!("specific:{patient}:{name}"),
        other => format!("general:{other}"),
    }
}

/// The key of a column of the index patient of the family (the first patient).
fn col(name: &str) -> String {
    column(Uuid::from_u128(1), name)
}

fn ids(page: &Value) -> Vec<Uuid> {
    page["variant_ids"]
        .as_array()
        .expect("ids")
        .iter()
        .map(|id| serde_json::from_value(id.clone()).expect("uuid"))
        .collect()
}

/// The start position of a variant of the family.
fn position(family: &Family, variant: &Uuid) -> i64 {
    let raw = &family.dataset.raw_data;
    raw.simple_variants.values().find(|simple| simple.variant_id == *variant)
        .expect("simple variant")
        .start_position
}

/// The variant of an occurrence of the family.
fn variant_of(family: &Family, occurrence: &Uuid) -> Uuid {
    family.dataset.raw_data.analysis_specific_variants[occurrence].variant_id
}

fn positions(family: &Family, page: &Value) -> Vec<i64> {
    ids(page).iter().map(|id| position(family, id)).collect()
}

/// The positions of the variants in the body of a complete filter response, ascending (the
/// default order of the table on one chromosome), each variant once.
fn kept_positions(family: &Family, complete: &Value) -> Vec<i64> {
    let mut positions: Vec<i64> = complete["raw_data"]["analysis_specific_variants"]
        .as_object()
        .expect("occurrences")
        .keys()
        .map(|key| position(family, &variant_of(family, &key.parse().expect("uuid"))))
        .collect();
    positions.sort_unstable();
    positions.dedup();
    positions
}

fn filter_positions(plugin: &dyn IPlugin, session: &str, family: &Family, settings: FilterSettings) -> Vec<i64> {
    let response = filter_with(plugin, USER, session, &serde_json::to_value(settings).expect("settings")).expect("filter succeeds");
    let complete: Value = serde_json::from_slice(&response.body).expect("JSON");
    kept_positions(family, &complete)
}

fn error_of(result: Result<impl std::fmt::Debug, PluginEndpointError>) -> (u16, String) {
    let error = result.expect_err("must be refused");
    (error.status, error.code)
}

#[test]
fn without_a_table_query_the_first_page_has_the_filtered_variants_in_the_default_order() {
    let (plugin, family) = ready();
    let response = get_table(&*plugin, USER, SESSION, None).expect("served");
    let page: Value = serde_json::from_slice(&response.body).expect("JSON");
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    assert!(kept.len() >= 6, "the family must have several surviving variants: {kept:?}");
    assert_eq!(page["total"], kept.len());
    assert_eq!(page["offset"], 0);
    assert_eq!(page["source"], "filtered");
    assert_eq!(positions(&family, &page), kept);
}

#[test]
fn the_pages_of_the_grid_cover_the_result_exactly_once() {
    let (plugin, family) = ready();
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    let mut seen: Vec<i64> = Vec::new();
    // The blocks of the grid: rows 0 to 4, 4 to 8, and 8 to 12 become minimum 0, 5, 9.
    for (minimum, maximum) in [(0, 4), (5, 8), (9, 12)] {
        let page = page(
            &*plugin,
            SESSION,
            json!({ "startrow": { "type": "integer", "minimum": minimum }, "endrow": { "type": "integer", "maximum": maximum } })
        );
        assert_eq!(page["total"], kept.len());
        assert_eq!(page["offset"], (if minimum == 0 { 0 } else { minimum - 1 }).min(kept.len()));
        seen.extend(positions(&family, &page));
    }
    assert_eq!(seen, kept);
}

#[test]
fn the_page_of_the_whole_result_has_the_records_of_every_patient_that_carries_its_variants() {
    let (plugin, family) = ready();
    let complete = filter_index_only(&*plugin, USER, SESSION, &family);
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } }));
    let kept = kept_positions(&family, &complete);
    assert_eq!(page["total"], kept.len());
    let in_page: BTreeSet<Uuid> = page["raw_data"]["analysis_specific_variants"]
        .as_object()
        .expect("occurrences")
        .keys()
        .map(|key| key.parse().expect("uuid"))
        .collect();
    // Every occurrence of the filter response is there, and the occurrences of the parents too.
    for key in complete["raw_data"]["analysis_specific_variants"].as_object().expect("occurrences").keys() {
        assert!(in_page.contains(&key.parse::<Uuid>().expect("uuid")), "{key}");
    }
    let expected: usize = crate::family_dataset::ROWS
        .iter()
        .filter(|row| row.index.is_some() && kept.contains(&row.pos))
        .map(|row| [row.index, row.father, row.mother].iter().flatten().count())
        .sum();
    assert_eq!(in_page.len(), expected);
}

#[test]
fn a_page_of_a_sorted_view_has_the_records_of_exactly_its_rows() {
    let (plugin, family) = ready();
    let page = page(
        &*plugin,
        SESSION,
        json!({
            "sorting": { "type": "name", "column": col("start_position"), "order": "desc" },
            "startrow": { "minimum": 3 }, "endrow": { "maximum": 5 }
        })
    );
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    // Rows 2 to 5 (zero-based) of the descending order.
    assert_eq!(positions(&family, &page), kept.iter().rev().skip(2).take(3).copied().collect::<Vec<_>>());
    let written: BTreeSet<Uuid> = page["raw_data"]["analysis_specific_variants"]
        .as_object()
        .expect("occurrences")
        .keys()
        .map(|key| variant_of(&family, &key.parse().expect("uuid")))
        .collect();
    assert_eq!(written, ids(&page).into_iter().collect::<BTreeSet<_>>());
}

#[test]
fn the_table_filter_and_sort_act_on_the_filtered_result_and_do_not_change_it() {
    let (plugin, family) = ready();
    let brca = page(
        &*plugin,
        SESSION,
        json!({ "filtering": { "conjunctions": [], "columns": [
            { "type": "name", "table": "patients", "pivot": col("hugo_symbol"), "expression": "contains+brca" }] } })
    );
    assert_eq!(brca["total"], 2);
    assert_eq!(positions(&family, &brca), vec![1001, 1002]);

    let by_depth = page(
        &*plugin,
        SESSION,
        json!({
            "sorting": { "column": col("t_alt_count"), "order": "desc" },
            "filtering": { "conjunctions": ["AND"], "columns": [
                { "pivot": col("t_alt_count"), "expression": "greaterThanOrEqual+20+AND+lessThanOrEqual+40" },
                { "pivot": col("clinvar_significance"), "expression": "notEqual+benign" }] }
        })
    );
    // Depth 20 to 40: 1001 (40), 1002 (30), 1008 (20), 1009 (35), 1010 (40); all but 1004 are not benign anyway.
    assert_eq!(positions(&family, &by_depth).len(), 5);
    let counts: Vec<i64> = positions(&family, &by_depth).iter().map(|position| match position {
        1001 | 1010 => 40,
        1002 => 30,
        1009 => 35,
        1008 => 20,
        other => panic!("unexpected position {other}"),
    }).collect();
    assert!(counts.windows(2).all(|pair| pair[0] >= pair[1]), "descending by depth: {counts:?}");

    // The filtered result itself is unchanged: asking again without a table query gives all rows.
    let all = page(&*plugin, SESSION, json!({}));
    assert_eq!(positions(&family, &all), kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family)));
}

#[test]
fn another_table_query_replaces_the_view_and_asking_again_gives_the_same_answer() {
    let (plugin, family) = ready();
    let first = json!({ "sorting": { "column": col("start_position"), "order": "desc" } });
    let second = json!({ "sorting": { "column": col("start_position"), "order": "asc" } });
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    let before = positions(&family, &page(&*plugin, SESSION, first.clone()));
    let other = positions(&family, &page(&*plugin, SESSION, second));
    let after = positions(&family, &page(&*plugin, SESSION, first));
    assert_eq!(before, kept.iter().rev().copied().collect::<Vec<_>>());
    assert_eq!(other, kept);
    assert_eq!(after, before);
}

#[test]
fn a_new_filter_run_changes_what_the_table_shows() {
    let (plugin, family) = ready();
    let before = page(&*plugin, SESSION, json!({}));
    let mut settings = FilterSettings { index_uuid: family.index, ..Default::default() };
    settings.simple_filter_parameter.is_panel_filter = true;
    settings.simple_filter_parameter.panel_gene_set = vec!["TP53".into()];
    let expected = filter_positions(&*plugin, SESSION, &family, settings);
    let narrowed = page(&*plugin, SESSION, json!({}));
    assert!(!expected.is_empty() && expected.len() < before["total"].as_u64().expect("total") as usize);
    assert_eq!(narrowed["total"], expected.len());
    assert_eq!(positions(&family, &narrowed), expected);
}

#[test]
fn the_views_of_two_sessions_do_not_interfere() {
    let (plugin, family) = ready();
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    // A second session of the same user with its own load and filter.
    load_patients(&*plugin, USER, "session-other", &[family.index, family.father, family.mother]).expect("load succeeds");
    let mut settings = FilterSettings { index_uuid: family.index, ..Default::default() };
    settings.simple_filter_parameter.is_panel_filter = true;
    settings.simple_filter_parameter.panel_gene_set = vec!["CFTR".into()];
    let expected_other = filter_positions(&*plugin, "session-other", &family, settings);

    let descending = json!({ "sorting": { "column": col("start_position"), "order": "desc" } });
    let mine = page(&*plugin, SESSION, descending.clone());
    let other = page(&*plugin, "session-other", json!({}));
    assert_eq!(positions(&family, &mine), kept.iter().rev().copied().collect::<Vec<_>>());
    assert_eq!(positions(&family, &other), expected_other);
    assert_eq!(positions(&family, &page(&*plugin, SESSION, descending)), kept.iter().rev().copied().collect::<Vec<_>>());
}

#[test]
fn asking_for_a_table_before_loading_is_not_found_and_after_loading_it_shows_the_loaded_variants() {
    let plugin = plugin_with_fake_database();
    assert_eq!(error_of(get_table(&*plugin, USER, SESSION, None)), (404, "snv_cache_not_found".to_owned()));

    let family = build_family();
    set_fake_payload(family_payload(&family));
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load succeeds");
    let response = get_table(&*plugin, USER, SESSION, None).expect("served without a filter");
    let page: Value = serde_json::from_slice(&response.body).expect("JSON");
    assert_eq!(page["source"], "loaded");
    assert_eq!(page["total"], crate::family_dataset::ROWS.len());
}

#[test]
fn a_new_load_drops_the_applied_filter_and_the_table_shows_the_loaded_variants_again() {
    let (plugin, family) = ready();
    assert_eq!(page(&*plugin, SESSION, json!({}))["source"], "filtered");
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("reload succeeds");
    let loaded = page(&*plugin, SESSION, json!({}));
    assert_eq!(loaded["source"], "loaded");
    assert_eq!(loaded["total"], crate::family_dataset::ROWS.len());
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    let filtered = page(&*plugin, SESSION, json!({}));
    assert_eq!(filtered["source"], "filtered");
    assert_eq!(filtered["total"], kept.len());
}

#[test]
fn the_table_of_another_user_is_not_served() {
    let (plugin, _) = ready();
    let (status, code) = error_of(get_table(&*plugin, "user-b", SESSION, None));
    assert_eq!((status, code.as_str()), (403, "variant_filter_owner_mismatch"));
}

#[test]
fn an_unusable_table_query_is_a_client_error() {
    let (plugin, _) = ready();
    let bad = [
        raw_query(json!({ "sorting": { "column": "general:no_such_column", "order": "asc" } })),
        // A column key needs its group; the old bare names no longer exist.
        raw_query(json!({ "sorting": { "column": "start_position", "order": "asc" } })),
        raw_query(json!({ "sorting": { "column": col("start_position"), "order": "sideways" } })),
        raw_query(json!({ "filtering": { "columns": [{ "pivot": col("t_alt_count"), "expression": "greaterThan+abc" }] } })),
        raw_query(json!({ "filtering": { "columns": [{ "pivot": col("t_alt_count"), "expression": "approximately+3" }] } })),
        raw_query(json!({ "startrow": { "minimum": 20 }, "endrow": { "maximum": 10 } })),
        "filter=!!!".to_owned(),
        format!("filter={}", STANDARD.encode("{\"unrelated\":true}")),
    ];
    for raw in bad {
        assert_eq!(error_of(get_table(&*plugin, USER, SESSION, Some(&raw))), (400, "invalid_table_query".to_owned()), "{raw}");
    }
}

#[test]
fn a_range_past_the_end_gives_an_empty_page_that_still_reports_the_total() {
    let (plugin, family) = ready();
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 101 }, "endrow": { "maximum": 200 } }));
    assert_eq!(page["total"], kept.len());
    assert!(page["variant_ids"].as_array().expect("ids").is_empty());
}

/// The family is loaded and not filtered: the table shows every loaded variant.
fn loaded() -> (Box<dyn IPlugin>, Family) {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load succeeds");
    (plugin, family)
}

const ALL: [i64; 11] = [1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1010, 9000];

#[test]
fn the_loaded_table_has_one_row_per_variant_of_every_patient_in_the_default_order() {
    let (plugin, family) = loaded();
    let page = page(&*plugin, SESSION, json!({}));
    assert_eq!(page["source"], "loaded");
    assert_eq!(page["total"], ALL.len());
    // The variant that only the father carries is there too.
    assert_eq!(positions(&family, &page), ALL.to_vec());
}

#[test]
fn a_table_filter_on_a_specific_column_of_one_patient_looks_at_that_patient_only() {
    let (plugin, family) = loaded();
    let filter = |patient: Uuid, expression: &str| {
        let page = page(
            &*plugin,
            SESSION,
            json!({ "filtering": { "conjunctions": [], "columns": [
                { "pivot": column(patient, "t_alt_count"), "expression": expression }] } })
        );
        positions(&family, &page)
    };
    assert_eq!(filter(family.father, "greaterThanOrEqual+30"), vec![1001, 1004, 1009, 9000]);
    assert_eq!(filter(family.mother, "greaterThanOrEqual+35"), vec![1004, 1010]);
    assert_eq!(filter(family.index, "greaterThanOrEqual+35"), vec![1001, 1004, 1009, 1010]);
    // A patient that does not carry a variant has no value for it.
    assert_eq!(filter(family.father, "blank"), vec![1002, 1003, 1005, 1006, 1008, 1010]);
}

#[test]
fn a_sort_on_the_specific_column_of_one_patient_puts_the_variants_without_a_value_last() {
    let (plugin, family) = loaded();
    let by = |patient: Uuid, order: &str| {
        positions(&family, &page(&*plugin, SESSION, json!({ "sorting": { "column": column(patient, "t_alt_count"), "order": order } })))
    };
    assert_eq!(by(family.father, "desc"), vec![1004, 1001, 1009, 9000, 1007, 1002, 1003, 1005, 1006, 1008, 1010]);
    assert_eq!(by(family.father, "asc"), vec![1007, 9000, 1009, 1001, 1004, 1002, 1003, 1005, 1006, 1008, 1010]);
}

#[test]
fn a_general_column_with_several_values_filters_on_one_value_and_sorts_on_all() {
    let (plugin, family) = loaded();
    let query = |expression: &str| {
        positions(&family, &page(
            &*plugin,
            SESSION,
            json!({ "filtering": { "conjunctions": [], "columns": [
                { "pivot": "general:sequence_ontology", "expression": expression }] } })
        ))
    };
    // 1009 has two consequence terms; one matching term is enough.
    assert_eq!(query("equals+missense_variant"), vec![1002, 1003, 1008, 1009]);
    assert_eq!(query("contains+synonymous"), vec![1004, 1009]);
    let sorted = positions(&family, &page(&*plugin, SESSION, json!({ "sorting": { "column": "general:sequence_ontology", "order": "asc" } })));
    assert_eq!(sorted, vec![1005, 1006, 1002, 1003, 1008, 1009, 1007, 1001, 9000, 1004, 1010]);
}

#[test]
fn switching_between_the_sources_gives_the_right_page_each_time() {
    let (plugin, family) = loaded();
    let first_loaded = positions(&family, &page(&*plugin, SESSION, json!({})));
    assert_eq!(first_loaded, ALL.to_vec());

    let complete = filter_index_only(&*plugin, USER, SESSION, &family);
    let kept = kept_positions(&family, &complete);
    let filtered = page(&*plugin, SESSION, json!({}));
    assert_eq!(filtered["source"], "filtered");
    assert_eq!(positions(&family, &filtered), kept);

    // The reset: a body of `null` drops the filter; the answer has the form of a filter run.
    let reset = filter_with(&*plugin, USER, SESSION, &Value::Null).expect("the reset succeeds");
    let reset: Value = serde_json::from_slice(&reset.body).expect("JSON");
    assert_eq!(reset["source"], "loaded");
    assert_eq!(complete["source"], "filtered");
    let back = page(&*plugin, SESSION, json!({}));
    assert_eq!(back["source"], "loaded");
    assert_eq!(positions(&family, &back), ALL.to_vec());

    filter_index_only(&*plugin, USER, SESSION, &family);
    let again = page(&*plugin, SESSION, json!({}));
    assert_eq!(again["source"], "filtered");
    assert_eq!(positions(&family, &again), kept);
}

#[test]
fn the_reset_answer_holds_the_first_occurrence_of_every_variant_of_every_patient() {
    let (plugin, _) = ready();
    let reset = filter_with(&*plugin, USER, SESSION, &Value::Null).expect("the reset succeeds");
    let reset: Value = serde_json::from_slice(&reset.body).expect("JSON");
    let occurrences: usize = crate::family_dataset::ROWS
        .iter()
        .map(|row| [row.index, row.father, row.mother].iter().flatten().count())
        .sum();
    assert_eq!(reset["kept_variant_count"], occurrences);
    assert_eq!(reset["raw_data"]["analysis_specific_variants"].as_object().expect("occurrences").len(), occurrences);
}

#[test]
fn a_reset_without_loaded_data_is_not_found() {
    let plugin = plugin_with_fake_database();
    assert_eq!(error_of(filter_with(&*plugin, USER, SESSION, &Value::Null)), (404, "snv_cache_not_found".to_owned()));
}
