//! The build of the table view: filter and sort over the rows (variants) of a source.
use crate::{ col, common::FixtureBuilder, parse };
use serde_json::json;
use std::collections::HashMap;
use uuid::Uuid;
use VariantFilter::{
    Application::{ filter_tuning::FilterTuning, table_view::build_table_view },
    Domain::{ Chromosome, SnvDataset, SnvLookups },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    /// The rows (variants) in the default order (chromosome, start, alt, ref, id).
    ids: Vec<Uuid>,
    /// `row id -> n_alt_count` (missing for some).
    counts: HashMap<Uuid, Option<i64>>,
    names: HashMap<Uuid, &'static str>,
}

/// Eight rows over chromosomes 1, 2, 10, X, and MT; some without `n_alt_count`.
fn data() -> Data {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let rows: [(Chromosome, i64, Option<&str>, &str, &str); 8] = [
        (Chromosome::MT, 10, Some("7"), "het", "mito"),
        (Chromosome::Ten, 50, Some("3"), "het", "ten_a"),
        (Chromosome::Ten, 20, None, "hom", "ten_b"),
        (Chromosome::Two, 5, Some("3"), "het", "two"),
        (Chromosome::One, 900, Some("12"), "hom", "one_b"),
        (Chromosome::One, 100, Some("12"), "het", "one_a"),
        (Chromosome::X, 1, Some("20"), "het", "x"),
        (Chromosome::Two, 6, None, "het", "two_b"),
    ];
    let mut counts = HashMap::new();
    let mut names = HashMap::new();
    let mut by_position = Vec::new();
    for (chromosome, position, count, zygosity, name) in rows {
        let variant = builder.add_variant(chromosome, position, "A", "G");
        let extra: Vec<(&str, &str)> = count.map(|value| ("n_alt_count", value)).into_iter().collect();
        builder.add_occurrence(variant, analysis, zygosity, &extra);
        let id = variant;
        counts.insert(id, count.map(|value| value.parse().expect("number")));
        names.insert(id, name);
        by_position.push((chromosome, position, id));
    }
    by_position.sort();
    let ids = by_position.into_iter().map(|(_, _, id)| id).collect();
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, ids, counts, names }
}

fn build(data: &Data, query: serde_json::Value, threads: usize) -> Vec<Uuid> {
    let query = parse(query, &data.lookups).expect("valid query");
    let tuning = FilterTuning { block_size: 2, threads };
    // The source delivers the rows in no particular order.
    let mut rows = data.ids.clone();
    rows.reverse();
    build_table_view(&data.dataset, &data.lookups, &rows, &query, &tuning)
}

fn query(sorting: serde_json::Value, columns: serde_json::Value, conjunctions: serde_json::Value) -> serde_json::Value {
    json!({ "tablefilterquery": { "properties": {
        "sorting": sorting,
        "filtering": { "conjunctions": conjunctions, "columns": columns } } } })
}

fn named(data: &Data, ids: &[Uuid]) -> Vec<&'static str> {
    ids.iter().map(|id| data.names[id]).collect()
}

#[test]
fn without_a_sort_the_rows_are_in_the_default_order_whatever_order_the_source_gives() {
    let data = data();
    let view = build(&data, query(json!(null), json!([]), json!([])), 1);
    assert_eq!(view, data.ids);
    assert_eq!(named(&data, &view), vec!["one_a", "one_b", "two", "two_b", "ten_b", "ten_a", "x", "mito"]);
}

#[test]
fn a_filter_keeps_the_survivors_in_the_default_order() {
    let data = data();
    let columns = json!([{ "pivot": col("n_alt_count"), "expression": "greaterThanOrEqual+7" }]);
    let view = build(&data, query(json!(null), columns, json!([])), 1);
    assert_eq!(named(&data, &view), vec!["one_a", "one_b", "x", "mito"]);
}

#[test]
fn a_sort_by_chromosome_follows_the_genome_order_and_descending_reverses_it() {
    let data = data();
    let asc = build(&data, query(json!({ "column": col("chromosome"), "order": "asc" }), json!([]), json!([])), 1);
    assert_eq!(named(&data, &asc), vec!["one_a", "one_b", "two", "two_b", "ten_b", "ten_a", "x", "mito"]);
    let desc = build(&data, query(json!({ "column": col("chromosome"), "order": "desc" }), json!([]), json!([])), 1);
    // Descending reverses the chromosome order; equal chromosomes stay ordered by position.
    assert_eq!(named(&data, &desc), vec!["mito", "x", "ten_b", "ten_a", "two", "two_b", "one_a", "one_b"]);
}

#[test]
fn a_sort_by_a_number_puts_missing_values_last_and_breaks_ties_by_the_id() {
    let data = data();
    let asc = build(&data, query(json!({ "column": col("n_alt_count"), "order": "asc" }), json!([]), json!([])), 1);
    let counts: Vec<Option<i64>> = asc.iter().map(|id| data.counts[id]).collect();
    assert_eq!(counts, vec![Some(3), Some(3), Some(7), Some(12), Some(12), Some(20), None, None]);
    // Ties (3, 3), (12, 12), and the two missing values are in the order of the ids.
    assert!(asc[0] < asc[1]);
    assert!(asc[3] < asc[4]);
    assert!(asc[6] < asc[7]);

    let desc = build(&data, query(json!({ "column": col("n_alt_count"), "order": "desc" }), json!([]), json!([])), 1);
    let counts: Vec<Option<i64>> = desc.iter().map(|id| data.counts[id]).collect();
    assert_eq!(counts, vec![Some(20), Some(12), Some(12), Some(7), Some(3), Some(3), None, None]);
    assert!(desc[1] < desc[2]);
    assert!(desc[6] < desc[7]);
}

#[test]
fn several_column_filters_are_combined_with_and_by_default_and_with_or_on_request() {
    let data = data();
    let columns = json!([
        { "pivot": col("n_alt_count"), "expression": "greaterThanOrEqual+7" },
        { "pivot": col("zygosity"), "expression": "equals+het" }
    ]);
    let and = build(&data, query(json!(null), columns.clone(), json!([])), 1);
    assert_eq!(named(&data, &and), vec!["one_a", "x", "mito"]);
    let or = build(&data, query(json!(null), columns, json!(["OR"])), 1);
    assert_eq!(named(&data, &or), vec!["one_a", "one_b", "two", "two_b", "ten_a", "x", "mito"]);
}

#[test]
fn filter_then_sort_equals_the_straightforward_computation() {
    let data = data();
    let columns = json!([
        { "pivot": col("n_alt_count"), "expression": "lessThanOrEqual+12" },
        { "pivot": col("chromosome"), "expression": "notEqual+MT" }
    ]);
    let view = build(&data, query(json!({ "column": col("n_alt_count"), "order": "asc" }), columns, json!(["AND"])), 1);

    let mut expected: Vec<(Option<i64>, Uuid)> = data.ids
        .iter()
        .filter(|id| data.counts[*id].is_some_and(|count| count <= 12) && data.names[*id] != "mito")
        .map(|id| (data.counts[id], *id))
        .collect();
    expected.sort();
    let expected: Vec<Uuid> = expected.into_iter().map(|(_, id)| id).collect();
    assert_eq!(view, expected);
}

#[test]
fn the_result_does_not_depend_on_the_thread_count_or_the_block_size() {
    let data = data();
    let columns = json!([{ "pivot": col("n_alt_count"), "expression": "greaterThanOrEqual+3" }]);
    let reference = build(&data, query(json!({ "column": col("n_alt_count"), "order": "desc" }), columns.clone(), json!([])), 1);
    for threads in [2, 3, 4, 16] {
        assert_eq!(
            build(&data, query(json!({ "column": col("n_alt_count"), "order": "desc" }), columns.clone(), json!([])), threads),
            reference,
            "{threads} threads"
        );
    }
}

#[test]
fn an_empty_list_and_a_filter_that_matches_nothing_give_an_empty_view() {
    let data = data();
    let parsed = parse(query(json!(null), json!([]), json!([])), &data.lookups).unwrap();
    assert!(
        build_table_view(&data.dataset, &data.lookups, &[], &parsed, &FilterTuning::DEFAULT).is_empty()
    );
    let nothing = json!([{ "pivot": col("n_alt_count"), "expression": "greaterThan+1000" }]);
    assert!(build(&data, query(json!(null), nothing, json!([])), 1).is_empty());
}

/// Two variant ids with the same chromosome, position, reference, and alternate allele are one
/// row (the one with the smaller id), whichever of them a patient carries.
#[test]
fn variants_with_the_same_alleles_make_one_row_and_a_filtered_source_lists_each_row_once() {
    use VariantFilter::Application::table_view::{ filtered_rows, loaded_rows };
    let mut builder = FixtureBuilder::default();
    let (_, first_analysis) = builder.add_patient_with_analysis();
    let (_, second_analysis) = builder.add_patient_with_analysis();
    let one = builder.add_variant(Chromosome::One, 10, "A", "G");
    let same = builder.add_variant(Chromosome::One, 10, "A", "G");
    let other = builder.add_variant(Chromosome::One, 11, "A", "G");
    let a = builder.add_occurrence(one, first_analysis, "het", &[]);
    let b = builder.add_occurrence(same, second_analysis, "het", &[]);
    let c = builder.add_occurrence(other, first_analysis, "het", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let representative = one.min(same);

    assert_eq!(lookups.rows().len(), 2);
    assert_eq!(lookups.row_of(&one), Some(representative));
    assert_eq!(lookups.row_of(&same), Some(representative));
    assert_eq!(loaded_rows(&lookups), { let mut rows = vec![representative, other]; rows.sort(); rows });
    let mut filtered = filtered_rows(&lookups, &[a, b, c]);
    filtered.sort();
    assert_eq!(filtered, loaded_rows(&lookups));
    assert_eq!(filtered_rows(&lookups, &[b]), vec![representative]);
    assert!(filtered_rows(&lookups, &[]).is_empty());
}
