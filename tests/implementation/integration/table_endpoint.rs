//! `GET /getSnvTable` end to end through the plugin: load a family, filter it, and read pages
//! with the table query of the UI (`TASK-010`). Only the host's database function is replaced.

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

fn ids(page: &Value) -> Vec<Uuid> {
    page["occurrence_ids"]
        .as_array()
        .expect("ids")
        .iter()
        .map(|id| serde_json::from_value(id.clone()).expect("uuid"))
        .collect()
}

/// The start position of an occurrence of the family.
fn position(family: &Family, occurrence: &Uuid) -> i64 {
    let raw = &family.dataset.raw_data;
    let variant = raw.analysis_specific_variants[occurrence].variant_id;
    raw.simple_variants.values().find(|simple| simple.variant_id == variant).expect("simple variant").start_position
}

fn positions(family: &Family, page: &Value) -> Vec<i64> {
    ids(page).iter().map(|id| position(family, id)).collect()
}

/// The positions of the occurrences in the body of a complete filter response, ascending (the
/// default order of a filtered result on one chromosome).
fn kept_positions(family: &Family, complete: &Value) -> Vec<i64> {
    let mut positions: Vec<i64> = complete["raw_data"]["analysis_specific_variants"]
        .as_object()
        .expect("occurrences")
        .keys()
        .map(|key| position(family, &key.parse().expect("uuid")))
        .collect();
    positions.sort_unstable();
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
fn without_a_table_query_the_first_page_has_the_filtered_result_in_its_own_order() {
    let (plugin, family) = ready();
    let response = get_table(&*plugin, USER, SESSION, None).expect("served");
    let page: Value = serde_json::from_slice(&response.body).expect("JSON");
    let kept = kept_positions(&family, &filter_index_only(&*plugin, USER, SESSION, &family));
    assert!(kept.len() >= 6, "the family must have several surviving variants: {kept:?}");
    assert_eq!(page["total"], kept.len());
    assert_eq!(page["offset"], 0);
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
fn the_page_of_the_whole_result_has_the_records_of_the_complete_filter_response() {
    let (plugin, family) = ready();
    let complete = filter_index_only(&*plugin, USER, SESSION, &family);
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } }));
    assert_eq!(page["raw_data"], complete["raw_data"]);
    assert_eq!(page["total"], complete["kept_variant_count"]);
}

#[test]
fn a_page_of_a_sorted_view_has_the_records_of_exactly_its_rows() {
    let (plugin, family) = ready();
    let page = page(
        &*plugin,
        SESSION,
        json!({
            "sorting": { "type": "name", "column": "start_position", "order": "desc" },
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
        .map(|key| key.parse().expect("uuid"))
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
            { "type": "name", "table": "patients", "pivot": "hugo_symbol", "expression": "contains+brca" }] } })
    );
    assert_eq!(brca["total"], 2);
    assert_eq!(positions(&family, &brca), vec![1001, 1002]);

    let by_depth = page(
        &*plugin,
        SESSION,
        json!({
            "sorting": { "column": "t_alt_count", "order": "desc" },
            "filtering": { "conjunctions": ["AND"], "columns": [
                { "pivot": "t_alt_count", "expression": "greaterThanOrEqual+20+AND+lessThanOrEqual+40" },
                { "pivot": "clinvar_significance", "expression": "notEqual+benign" }] }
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
    let first = json!({ "sorting": { "column": "start_position", "order": "desc" } });
    let second = json!({ "sorting": { "column": "start_position", "order": "asc" } });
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

    let descending = json!({ "sorting": { "column": "start_position", "order": "desc" } });
    let mine = page(&*plugin, SESSION, descending.clone());
    let other = page(&*plugin, "session-other", json!({}));
    assert_eq!(positions(&family, &mine), kept.iter().rev().copied().collect::<Vec<_>>());
    assert_eq!(positions(&family, &other), expected_other);
    assert_eq!(positions(&family, &page(&*plugin, SESSION, descending)), kept.iter().rev().copied().collect::<Vec<_>>());
}

#[test]
fn asking_for_a_table_before_loading_or_filtering_is_not_found() {
    let plugin = plugin_with_fake_database();
    assert_eq!(error_of(get_table(&*plugin, USER, SESSION, None)), (404, "snv_cache_not_found".to_owned()));

    let family = build_family();
    set_fake_payload(family_payload(&family));
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("load succeeds");
    assert_eq!(error_of(get_table(&*plugin, USER, SESSION, None)), (404, "filtered_result_not_found".to_owned()));
}

#[test]
fn a_filtered_result_of_an_older_load_counts_as_not_found() {
    let (plugin, family) = ready();
    let total = page(&*plugin, SESSION, json!({}))["total"].clone();
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother]).expect("reload succeeds");
    assert_eq!(error_of(get_table(&*plugin, USER, SESSION, None)), (404, "filtered_result_not_found".to_owned()));
    filter_index_only(&*plugin, USER, SESSION, &family);
    assert_eq!(page(&*plugin, SESSION, json!({}))["total"], total);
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
        raw_query(json!({ "sorting": { "column": "no_such_column", "order": "asc" } })),
        raw_query(json!({ "sorting": { "column": "start_position", "order": "sideways" } })),
        raw_query(json!({ "filtering": { "columns": [{ "pivot": "t_alt_count", "expression": "greaterThan+abc" }] } })),
        raw_query(json!({ "filtering": { "columns": [{ "pivot": "t_alt_count", "expression": "approximately+3" }] } })),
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
    assert!(page["occurrence_ids"].as_array().expect("ids").is_empty());
}
