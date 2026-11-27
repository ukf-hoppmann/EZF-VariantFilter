//! The table query: the JSON the UI sends becomes a typed query; unusable input is reported as
//! `InvalidTableQuery`.
use crate::{ col, common::FixtureBuilder, filter_query, parse, sort_query };
use serde_json::json;
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ Column, Join, RowRange, SortDirection, Test },
    Domain::{ Annotation::AnnotationKind, Chromosome, SnvLookups, VariantFilterError },
};

fn lookups() -> SnvLookups {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::One, 10, "A", "G");
    builder.add_occurrence(
        variant,
        analysis,
        "het",
        &[("n_alt_count", "12"), ("sequence_ontology", "missense_variant"), ("is_flag", "true"), ("score", "0.5")]
    );
    crate::common::build_lookups(&builder.build())
}

fn invalid(result: Result<impl std::fmt::Debug, VariantFilterError>) -> String {
    match result {
        Err(VariantFilterError::InvalidTableQuery { detail }) => detail,
        other => panic!("expected InvalidTableQuery, got {other:?}"),
    }
}

#[test]
fn the_query_of_the_ui_becomes_a_typed_query() {
    let lookups = lookups();
    let query = crate::parse(
        json!({
            "tablefilterquery": {
                "type": "object",
                "properties": {
                    "sorting": { "type": "name", "column": col("n_alt_count"), "order": "desc" },
                    "filtering": {
                        "type": "object",
                        "description": "",
                        "conjunctions": ["OR"],
                        "columns": [
                            { "type": "name", "table": "patients", "pivot": col("n_alt_count"),
                              "expression": "greaterThanOrEqual+10+AND+lessThanOrEqual+30" },
                            { "type": "id", "table": "String", "pivot": col("sequence_ontology"),
                              "expression": "contains+missense" }
                        ]
                    },
                    "startrow": { "type": "integer", "description": "", "minimum": 101 },
                    "endrow": { "type": "integer", "description": "", "maximum": 200 }
                },
                "required": []
            }
        }),
        &lookups
    ).expect("a valid query");

    let sort = query.sort.expect("a sort");
    assert_eq!(
        sort.column,
        Column::Specific { patient: Uuid::from_u128(1), name: "n_alt_count".into(), kind: AnnotationKind::Integer }
    );
    assert_eq!(sort.direction, SortDirection::Desc);
    assert_eq!(query.range, RowRange { start: 100, end: 200 });
    assert_eq!(query.filters.len(), 2);
    assert_eq!(query.joins, vec![Join::Or]);
    assert_eq!(query.filters[0].first, Test::Number(VariantFilter::Application::table_view::NumberCmp::Ge, 10.0));
    assert_eq!(query.filters[0].rest.len(), 1);
    assert_eq!(query.filters[0].rest[0].0, Join::And);
    assert_eq!(
        query.filters[1].first,
        Test::Text(VariantFilter::Application::table_view::TextCmp::Contains, "missense".into())
    );
}

#[test]
fn a_query_without_filter_sort_and_rows_asks_for_the_first_page() {
    let lookups = lookups();
    let query = parse(
        json!({ "tablefilterquery": { "properties": { "sorting": null, "startrow": null, "endrow": null } } }),
        &lookups
    ).expect("an empty query is valid");
    assert!(query.sort.is_none());
    assert!(query.filters.is_empty());
    assert_eq!(query.range, RowRange { start: 0, end: 100 });
}

#[test]
fn the_rows_of_the_ui_become_a_zero_based_half_open_range() {
    let lookups = lookups();
    let range = |minimum: i64, maximum: i64| {
        parse(
            json!({ "tablefilterquery": { "properties": {
                "startrow": { "minimum": minimum }, "endrow": { "maximum": maximum } } } }),
            &lookups
        ).map(|query| query.range)
    };
    assert_eq!(range(0, 100).unwrap(), RowRange { start: 0, end: 100 });
    assert_eq!(range(1, 100).unwrap(), RowRange { start: 0, end: 100 });
    assert_eq!(range(101, 200).unwrap(), RowRange { start: 100, end: 200 });
}

#[test]
fn a_missing_end_row_asks_for_one_default_page_and_a_huge_page_is_capped() {
    let lookups = lookups();
    let only_start = parse(
        json!({ "tablefilterquery": { "properties": { "startrow": { "minimum": 201 } } } }),
        &lookups
    ).unwrap();
    assert_eq!(only_start.range, RowRange { start: 200, end: 300 });
    let huge = parse(
        json!({ "tablefilterquery": { "properties": { "endrow": { "maximum": 5000000 } } } }),
        &lookups
    ).unwrap();
    assert_eq!(huge.range, RowRange { start: 0, end: 1000 });
}

#[test]
fn rows_that_do_not_make_a_range_are_rejected() {
    let lookups = lookups();
    for (minimum, maximum) in [(-1, 10), (11, 10), (5, -3)] {
        let detail = invalid(
            parse(
                json!({ "tablefilterquery": { "properties": {
                    "startrow": { "minimum": minimum }, "endrow": { "maximum": maximum } } } }),
                &lookups
            )
        );
        assert!(detail.contains("row"), "{detail}");
    }
}

#[test]
fn sort_order_is_asc_or_desc_in_any_case() {
    let lookups = lookups();
    assert_eq!(parse(sort_query(&col("n_alt_count"), "ASC"), &lookups).unwrap().sort.unwrap().direction, SortDirection::Asc);
    assert_eq!(parse(sort_query(&col("n_alt_count"), "desc"), &lookups).unwrap().sort.unwrap().direction, SortDirection::Desc);
    invalid(parse(sort_query(&col("n_alt_count"), "sideways"), &lookups));
}

#[test]
fn built_in_columns_and_annotation_names_are_known_and_other_names_are_not() {
    let lookups = lookups();
    for name in ["chromosome", "start_position", "end_position", "reference_allele", "alt_allele", "zygosity", "score", "sequence_ontology"] {
        assert!(parse(sort_query(&col(name), "asc"), &lookups).is_ok(), "{name}");
    }
    let detail = invalid(parse(sort_query("general:no_such_column", "asc"), &lookups));
    assert!(detail.contains("no_such_column"), "{detail}");
    invalid(parse(filter_query("general:no_such_column", "equals+1"), &lookups));
}

#[test]
fn a_column_key_needs_a_group_a_known_name_and_for_a_specific_one_a_known_patient() {
    let lookups = lookups();
    // No group, an unknown group, and the old bare names.
    for key in ["chromosome", "n_alt_count", "other:chromosome", ":chromosome"] {
        invalid(parse(sort_query(key, "asc"), &lookups));
    }
    // A built-in name needs the group `variant`, an annotation is not a built-in column.
    invalid(parse(sort_query("general:chromosome", "asc"), &lookups));
    invalid(parse(sort_query("variant:score", "asc"), &lookups));
    // A general name is not a specific column and the other way round.
    invalid(parse(sort_query("general:score", "asc"), &lookups));
    invalid(parse(sort_query(&format!("specific:{}:sequence_ontology", Uuid::from_u128(1)), "asc"), &lookups));
    // A patient that is not loaded, and a patient that is not a UUID.
    invalid(parse(sort_query(&format!("specific:{}:score", Uuid::from_u128(99)), "asc"), &lookups));
    invalid(parse(sort_query("specific:not-a-uuid:score", "asc"), &lookups));
    invalid(parse(sort_query("specific:score", "asc"), &lookups));
}

#[test]
fn a_value_with_a_plus_sign_stays_one_value() {
    let lookups = lookups();
    let query = parse(filter_query(&col("sequence_ontology"), "contains+a+b"), &lookups).unwrap();
    assert_eq!(
        query.filters[0].first,
        Test::Text(VariantFilter::Application::table_view::TextCmp::Contains, "a+b".into())
    );
    let query = parse(filter_query(&col("sequence_ontology"), "equals+AND"), &lookups).unwrap();
    assert_eq!(
        query.filters[0].first,
        Test::Text(VariantFilter::Application::table_view::TextCmp::Equals, "AND".into())
    );
}

#[test]
fn blank_and_not_blank_need_no_value() {
    let lookups = lookups();
    assert_eq!(parse(filter_query(&col("score"), "blank"), &lookups).unwrap().filters[0].first, Test::Blank);
    assert_eq!(parse(filter_query(&col("score"), "notBlank"), &lookups).unwrap().filters[0].first, Test::NotBlank);
}

#[test]
fn the_operator_and_the_value_must_fit_the_column() {
    let lookups = lookups();
    // Number operators need a number.
    invalid(parse(filter_query(&col("n_alt_count"), "greaterThan+abc"), &lookups));
    // A number operator on a text column parses the stored text as a number, so the value must be one.
    assert!(parse(filter_query(&col("score"), "lessThan+0.7"), &lookups).is_ok());
    // A boolean column takes equals and notEqual with true or false only.
    assert!(parse(filter_query(&col("is_flag"), "equals+true"), &lookups).is_ok());
    invalid(parse(filter_query(&col("is_flag"), "equals+maybe"), &lookups));
    invalid(parse(filter_query(&col("is_flag"), "contains+tr"), &lookups));
    // The chromosome is text, positions are numbers.
    assert!(parse(filter_query(&col("chromosome"), "equals+X"), &lookups).is_ok());
    invalid(parse(filter_query(&col("chromosome"), "lessThan+3"), &lookups));
    assert!(parse(filter_query(&col("start_position"), "greaterThan+100"), &lookups).is_ok());
    invalid(parse(filter_query(&col("start_position"), "contains+1"), &lookups));
    // Unknown operators and empty expressions.
    invalid(parse(filter_query(&col("n_alt_count"), "approximately+3"), &lookups));
    invalid(parse(filter_query(&col("n_alt_count"), ""), &lookups));
    invalid(parse(filter_query(&col("n_alt_count"), "equals"), &lookups));
    invalid(parse(filter_query(&col("n_alt_count"), "equals+1+AND"), &lookups));
}

#[test]
fn the_conjunctions_between_columns_default_to_and() {
    let lookups = lookups();
    let columns = json!([
        { "pivot": col("n_alt_count"), "expression": "equals+1" },
        { "pivot": col("score"), "expression": "equals+1" },
        { "pivot": col("zygosity"), "expression": "equals+het" }
    ]);
    let with = |conjunctions: serde_json::Value| {
        parse(
            json!({ "tablefilterquery": { "properties": { "filtering": {
                "conjunctions": conjunctions, "columns": columns } } } }),
            &lookups
        )
    };
    assert_eq!(with(json!([])).unwrap().joins, vec![Join::And, Join::And]);
    assert_eq!(with(json!(["OR"])).unwrap().joins, vec![Join::Or, Join::And]);
    assert_eq!(with(json!(["and", "or", "AND"])).unwrap().joins, vec![Join::And, Join::Or]);
    invalid(with(json!(["XOR"])));
}

#[test]
fn the_fingerprint_names_filter_and_sort_but_not_the_rows() {
    let lookups = lookups();
    let with_rows = |minimum: i64, maximum: i64, expression: &str| {
        parse(
            json!({ "tablefilterquery": { "properties": {
                "sorting": { "column": col("n_alt_count"), "order": "asc" },
                "filtering": { "conjunctions": [], "columns": [
                    { "pivot": col("n_alt_count"), "expression": expression }] },
                "startrow": { "minimum": minimum }, "endrow": { "maximum": maximum } } } }),
            &lookups
        ).unwrap()
    };
    assert_eq!(with_rows(0, 100, "equals+1").fingerprint(), with_rows(101, 200, "equals+1").fingerprint());
    assert_ne!(with_rows(0, 100, "equals+1").fingerprint(), with_rows(0, 100, "equals+2").fingerprint());
}
