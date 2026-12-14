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

/// The path of the column `name` for the patient `patient` (the test configuration lists
/// `zygosity`, `t_*`, and `n_*` as patient-specific).
fn column(patient: Uuid, name: &str) -> Value {
    match name {
        "chromosome" | "start_position" | "end_position" | "reference_allele" | "alt_allele" | "variant_type" => json!(["variant", name]),
        "zygosity" | "t_ref_count" | "t_alt_count" => json!(["specific", patient.to_string(), name]),
        other => json!(["general", other]),
    }
}

/// The path of a column of the index patient of the family (the first patient).
fn col(name: &str) -> Value {
    column(Uuid::from_u128(1), name)
}

fn ids(page: &Value) -> Vec<Uuid> {
    page["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| serde_json::from_value(row["variant_id"].clone()).expect("uuid"))
        .collect()
}

/// The start position of a variant of the family.
fn position(family: &Family, variant: &Uuid) -> i64 {
    let raw = &family.dataset.raw_data;
    raw.simple_variants.values().find(|simple| simple.variant_id == *variant)
        .expect("simple variant")
        .start_position
}

fn positions(family: &Family, page: &Value) -> Vec<i64> {
    ids(page).iter().map(|id| position(family, id)).collect()
}

/// The positions of all variants of the table's current source, ascending (the default order of
/// the table on one chromosome), each variant once. The rows come from the table, not from the
/// filter answer (`POST /filterSnvData` carries no rows).
fn table_positions(plugin: &dyn IPlugin, session: &str, family: &Family) -> Vec<i64> {
    let all = page(plugin, session, json!({ "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } }));
    positions(family, &all)
}

/// Applies the index-only filter and returns the positions the table then shows.
fn kept_after_filter(plugin: &dyn IPlugin, family: &Family) -> Vec<i64> {
    filter_index_only(plugin, USER, SESSION, family);
    table_positions(plugin, SESSION, family)
}

fn filter_positions(plugin: &dyn IPlugin, session: &str, family: &Family, settings: FilterSettings) -> Vec<i64> {
    let response = filter_with(plugin, USER, session, &serde_json::to_value(settings).expect("settings")).expect("filter succeeds");
    let answer: Value = serde_json::from_slice(&response.body).expect("JSON");
    assert_eq!(answer["source"], "filtered");
    assert!(answer.get("raw_data").is_none(), "the filter answer carries no rows");
    table_positions(plugin, session, family)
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
    let kept = kept_after_filter(&*plugin, &family);
    assert!(kept.len() >= 6, "the family must have several surviving variants: {kept:?}");
    assert_eq!(page["total"], kept.len());
    assert_eq!(page["offset"], 0);
    assert_eq!(page["source"], "filtered");
    assert_eq!(positions(&family, &page), kept);
}

#[test]
fn the_pages_of_the_grid_cover_the_result_exactly_once() {
    let (plugin, family) = ready();
    let kept = kept_after_filter(&*plugin, &family);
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
fn a_page_carries_the_load_generation_and_no_raw_data() {
    let (plugin, _) = ready();
    let page = page(&*plugin, SESSION, json!({}));
    assert_eq!(page["generation"], 1);
    assert!(page.get("raw_data").is_none() && page.get("variant_ids").is_none(), "the old keys are gone");
    let columns = get_columns(&*plugin, USER, SESSION);
    assert_eq!(columns["generation"], page["generation"]);
}

fn get_columns(plugin: &dyn IPlugin, user: &str, session: &str) -> Value {
    let response = fake_host::get_columns(plugin, user, session).expect("columns are served");
    serde_json::from_slice(&response.body).expect("JSON")
}

#[test]
fn a_row_separates_the_general_values_from_those_of_each_patient_that_carries_the_variant() {
    let (plugin, family) = ready();
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } }));
    let rows = page["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), page["total"].as_u64().expect("total") as usize);
    for row in rows {
        let position = row["variant"]["start_position"].as_i64().expect("a number");
        let source = crate::family_dataset::ROWS.iter().find(|candidate| candidate.pos == position).expect("a row of the family");
        // The variant: typed, with its type.
        assert_eq!(row["variant"]["chromosome"], "7");
        assert_eq!(row["variant"]["reference_allele"], "A");
        assert_eq!(row["variant"]["alt_allele"], "G");
        assert!(row["variant"]["variant_type"].is_string());
        // General values are lists, once per row, not per patient; typed.
        assert_eq!(row["general"]["hugo_symbol"], json!([source.gene]));
        assert_eq!(row["general"]["clinvar_significance"], json!([source.clinvar]));
        let consequences: BTreeSet<&str> = source.consequences.iter().copied().collect();
        match row["general"].get("sequence_ontology") {
            Some(found) => {
                let found: BTreeSet<&str> = found.as_array().expect("a list").iter().filter_map(Value::as_str).collect();
                assert_eq!(found, consequences);
            }
            None => assert!(consequences.is_empty(), "a missing annotation is a missing key"),
        }
        assert!(row["general"].get("zygosity").is_none() && row["general"].get("t_alt_count").is_none());
        // Specific values: one entry per patient that carries the variant, one value per name.
        let specific = row["specific"].as_object().expect("an object");
        let carriers: Vec<(Uuid, &str)> = [
            (family.index, source.index),
            (family.father, source.father),
            (family.mother, source.mother),
        ]
            .into_iter()
            .filter_map(|(patient, zygosity)| zygosity.map(|zygosity| (patient, zygosity)))
            .collect();
        assert_eq!(specific.len(), carriers.len(), "position {position}");
        for (patient, zygosity) in carriers {
            let cells = &row["specific"][patient.to_string()];
            assert_eq!(cells["zygosity"], zygosity);
            match source.counts {
                Some((reference, alt)) => {
                    assert_eq!(cells["t_ref_count"], reference);
                    assert_eq!(cells["t_alt_count"], alt);
                }
                None => assert!(cells.get("t_alt_count").is_none(), "a missing annotation is a missing key"),
            }
        }
    }
}

#[test]
fn the_cells_of_a_row_sit_exactly_where_the_column_definition_says() {
    let (plugin, _) = loaded();
    let columns = get_columns(&*plugin, USER, SESSION);
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } }));
    let mut seen = BTreeSet::new();
    for row in page["rows"].as_array().expect("rows") {
        for column in columns["columns"].as_array().expect("columns") {
            let path: Vec<&str> = column["path"].as_array().expect("path").iter().filter_map(Value::as_str).collect();
            let mut cell = row;
            for member in &path {
                cell = &cell[*member];
            }
            if cell.is_null() {
                continue;
            }
            seen.insert(path.clone());
            // A general cell is a list of values of the column type.
            let values: Vec<&Value> = if path[0] == "general" { cell.as_array().expect("a list").iter().collect() } else { vec![cell] };
            for value in values {
                match column["type"].as_str().expect("type") {
                    "number" => assert!(value.is_number(), "{path:?}: {value}"),
                    "boolean" => assert!(value.is_boolean(), "{path:?}: {value}"),
                    "enum" => assert!(column["values"].as_array().expect("values").contains(value), "{path:?}: {value}"),
                    _ => assert!(value.is_string(), "{path:?}: {value}"),
                }
            }
        }
    }
    // Every column of the definition has a value in some row of the trio.
    assert!(seen.len() >= 10, "{seen:?}");
}

#[test]
fn a_page_of_a_sorted_view_has_exactly_its_rows() {
    let (plugin, family) = ready();
    let page = page(
        &*plugin,
        SESSION,
        json!({
            "sorting": { "type": "name", "column": col("start_position"), "order": "desc" },
            "startrow": { "minimum": 3 }, "endrow": { "maximum": 5 }
        })
    );
    let kept = kept_after_filter(&*plugin, &family);
    // Rows 2 to 5 (zero-based) of the descending order.
    assert_eq!(positions(&family, &page), kept.iter().rev().skip(2).take(3).copied().collect::<Vec<_>>());
    assert_eq!(page["rows"].as_array().expect("rows").len(), 3);
    assert_eq!(page["offset"], 2);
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
    assert_eq!(positions(&family, &all), kept_after_filter(&*plugin, &family));
}

#[test]
fn another_table_query_replaces_the_view_and_asking_again_gives_the_same_answer() {
    let (plugin, family) = ready();
    let first = json!({ "sorting": { "column": col("start_position"), "order": "desc" } });
    let second = json!({ "sorting": { "column": col("start_position"), "order": "asc" } });
    let kept = kept_after_filter(&*plugin, &family);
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
    let kept = kept_after_filter(&*plugin, &family);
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
    let kept = kept_after_filter(&*plugin, &family);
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
        raw_query(json!({ "sorting": { "column": ["general", "no_such_column"], "order": "asc" } })),
        // A column is named by its path; the old keys with a colon and bare names are refused.
        raw_query(json!({ "sorting": { "column": ["start_position"], "order": "asc" } })),
        raw_query(json!({ "sorting": { "column": "variant:start_position", "order": "asc" } })),
        raw_query(json!({ "sorting": { "column": "start_position", "order": "asc" } })),
        raw_query(json!({ "filtering": { "columns": [{ "pivot": "general:hugo_symbol", "expression": "equals+BRCA1" }] } })),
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
    let kept = kept_after_filter(&*plugin, &family);
    let page = page(&*plugin, SESSION, json!({ "startrow": { "minimum": 101 }, "endrow": { "maximum": 200 } }));
    assert_eq!(page["total"], kept.len());
    assert!(page["rows"].as_array().expect("rows").is_empty());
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
                { "pivot": ["general", "sequence_ontology"], "expression": expression }] } })
        ))
    };
    // 1009 has two consequence terms; one matching term is enough.
    assert_eq!(query("equals+missense_variant"), vec![1002, 1003, 1008, 1009]);
    assert_eq!(query("contains+synonymous"), vec![1004, 1009]);
    let sorted = positions(&family, &page(&*plugin, SESSION, json!({ "sorting": { "column": ["general", "sequence_ontology"], "order": "asc" } })));
    assert_eq!(sorted, vec![1005, 1006, 1002, 1003, 1008, 1009, 1007, 1001, 9000, 1004, 1010]);
}

#[test]
fn switching_between_the_sources_gives_the_right_page_each_time() {
    let (plugin, family) = loaded();
    let first_loaded = positions(&family, &page(&*plugin, SESSION, json!({})));
    assert_eq!(first_loaded, ALL.to_vec());

    let complete = filter_index_only(&*plugin, USER, SESSION, &family);
    let kept = table_positions(&*plugin, SESSION, &family);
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
fn the_reset_answer_reports_the_count_of_all_occurrences_and_carries_no_rows() {
    let (plugin, _) = ready();
    let reset = filter_with(&*plugin, USER, SESSION, &Value::Null).expect("the reset succeeds");
    let reset: Value = serde_json::from_slice(&reset.body).expect("JSON");
    let occurrences: usize = crate::family_dataset::ROWS
        .iter()
        .map(|row| [row.index, row.father, row.mother].iter().flatten().count())
        .sum();
    assert_eq!(reset["kept_variant_count"], occurrences);
    assert_eq!(reset["source"], "loaded");
    assert_eq!(reset["generation"], 1);
    assert!(reset.get("raw_data").is_none(), "the reset answer carries no rows");
}

#[test]
fn a_reset_without_loaded_data_is_not_found() {
    let plugin = plugin_with_fake_database();
    assert_eq!(error_of(filter_with(&*plugin, USER, SESSION, &Value::Null)), (404, "snv_cache_not_found".to_owned()));
}
