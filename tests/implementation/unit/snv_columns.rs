//! Unit tests of the column definition (`Domain::Columns`, `TASK-052`): content, order, types,
//! and the JSON form, built from the lookups of a loaded dataset.
#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../functional/filters/family_dataset.rs"]
mod family_dataset;

use family_dataset::build_family;
use serde_json::{ Value, json };
use std::collections::BTreeSet;
use uuid::Uuid;
use VariantFilter::Domain::{ ColumnGroup, ColumnType, SnvColumns };

fn names(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

fn as_json(columns: &SnvColumns) -> Value {
    serde_json::to_value(columns.as_slice()).expect("columns serialize")
}

#[test]
fn the_variant_fields_come_first_with_their_types() {
    let columns = SnvColumns::build(&names(&[]), &names(&[]), &[]);

    let found: Vec<(&str, ColumnType)> = columns
        .as_slice()
        .iter()
        .map(|column| (column.label.as_str(), column.column_type))
        .collect();
    assert_eq!(
        found,
        vec![
            ("chromosome", ColumnType::Text),
            ("start_position", ColumnType::Number),
            ("end_position", ColumnType::Number),
            ("reference_allele", ColumnType::Text),
            ("alt_allele", ColumnType::Text),
            ("variant_type", ColumnType::Text),
        ]
    );
    assert!(columns.as_slice().iter().all(|column| column.group == ColumnGroup::Variant));
    assert_eq!(as_json(&columns)[0], json!({
        "path": ["variant", "chromosome"], "group": "variant", "label": "chromosome", "type": "text"
    }));
}

#[test]
fn general_columns_follow_alphabetically_and_specific_ones_come_per_patient_in_order() {
    let first = Uuid::from_u128(2);
    let second = Uuid::from_u128(1);
    let columns = SnvColumns::build(
        &names(&["hugo_symbol", "clinvar_significance"]),
        &names(&["zygosity", "t_alt_count"]),
        &[first, second]
    );

    let paths: Vec<Vec<String>> = columns.as_slice().iter().skip(6).map(|column| column.path.clone()).collect();
    let expected: Vec<Vec<String>> = vec![
        vec!["general".into(), "clinvar_significance".into()],
        vec!["general".into(), "hugo_symbol".into()],
        vec!["specific".into(), first.to_string(), "t_alt_count".into()],
        vec!["specific".into(), first.to_string(), "zygosity".into()],
        vec!["specific".into(), second.to_string(), "t_alt_count".into()],
        vec!["specific".into(), second.to_string(), "zygosity".into()]
    ];
    assert_eq!(paths, expected, "the patients keep the order they are given in");
}

#[test]
fn types_follow_the_annotation_kind_and_unknown_names_are_text() {
    let patient = Uuid::from_u128(1);
    let columns = SnvColumns::build(
        &names(&["is_oncogene", "is_hotspot", "is_flag", "is_tumorsuppressor", "is_gene_positive_list", "rare_new_annotation"]),
        &names(&["zygosity", "t_ref_count", "t_alt_count", "n_ref_count", "n_alt_count"]),
        &[patient]
    );
    let type_of = |label: &str| {
        columns.as_slice().iter().find(|column| column.label == label).expect("column exists").column_type
    };

    for boolean in ["is_oncogene", "is_hotspot", "is_flag", "is_tumorsuppressor", "is_gene_positive_list"] {
        assert_eq!(type_of(boolean), ColumnType::Boolean, "{boolean}");
    }
    for number in ["t_ref_count", "t_alt_count", "n_ref_count", "n_alt_count"] {
        assert_eq!(type_of(number), ColumnType::Number, "{number}");
    }
    assert_eq!(type_of("zygosity"), ColumnType::Enum);
    assert_eq!(type_of("rare_new_annotation"), ColumnType::Text);
}

#[test]
fn only_the_enum_has_values_and_they_are_the_zygosity_states() {
    let patient = Uuid::from_u128(1);
    let columns = SnvColumns::build(&names(&["hugo_symbol"]), &names(&["zygosity", "t_alt_count"]), &[patient]);

    let json = as_json(&columns);
    let zygosity = json
        .as_array()
        .and_then(|all| all.iter().find(|column| column["label"] == "zygosity"))
        .expect("zygosity column");
    assert_eq!(zygosity["type"], "enum");
    assert_eq!(zygosity["values"], json!(["het", "hom", "loh", "unk"]));
    assert_eq!(zygosity["group"], "specific");
    for column in json.as_array().expect("array") {
        if column["type"] != "enum" {
            assert!(column.get("values").is_none(), "{column} has no values");
        }
    }
}

#[test]
fn the_label_is_the_annotation_name_and_the_paths_are_unique_even_for_odd_names() {
    let patient = Uuid::from_u128(1);
    let columns = SnvColumns::build(&names(&["a:b", "a.b", "start_position"]), &names(&["x:y.z"]), &[patient]);

    let mut paths = BTreeSet::new();
    for column in columns.as_slice() {
        assert!(paths.insert(column.path.clone()), "path {:?} is unique", column.path);
        assert_eq!(&column.label, column.path.last().expect("path is not empty"));
    }
    // A general annotation named like a variant field does not collide with it.
    assert!(paths.contains(&vec!["general".to_owned(), "start_position".to_owned()]));
    assert!(paths.contains(&vec!["variant".to_owned(), "start_position".to_owned()]));
}

#[test]
fn the_lookups_of_a_loaded_dataset_carry_the_definition_of_its_patients_and_annotations() {
    let family = build_family();
    let lookups = common::build_lookups(&family.dataset);

    let columns = lookups.columns().as_slice();

    // Variant fields, the general names, and every patient with every patient-specific name.
    let expected = 6 + lookups.general_names().len() + lookups.patients().len() * lookups.specific_names().len();
    assert_eq!(columns.len(), expected);
    assert_eq!(lookups.patients().len(), 3);
    let specific: Vec<&Vec<String>> = columns
        .iter()
        .filter(|column| column.group == ColumnGroup::Specific)
        .map(|column| &column.path)
        .collect();
    for (position, patient) in lookups.patients().iter().enumerate() {
        let block = &specific[position * lookups.specific_names().len()..][..lookups.specific_names().len()];
        assert!(block.iter().all(|path| path[1] == patient.to_string()), "patients are in the order of `patients()`");
    }
    assert!(columns.iter().any(|column| column.path == ["general", "hugo_symbol"]));
    assert!(columns.iter().any(|column| column.path == ["general", "sequence_ontology"]));
}

/// `TASK-053`: the column definition and the rows of a page agree on the path of every value and
/// the table query names a column with the same path.
#[test]
fn every_path_of_the_definition_is_a_column_of_the_table_query() {
    use VariantFilter::Application::table_view::parse_table_query;
    let family = build_family();
    let lookups = common::build_lookups(&family.dataset);
    assert!(!lookups.columns().as_slice().is_empty());
    for column in lookups.columns().as_slice() {
        let root = serde_json::from_value(json!({ "tablefilterquery": { "properties": {
            "sorting": { "column": column.path, "order": "asc" },
            "filtering": { "columns": [{ "pivot": column.path, "expression": "notBlank" }] }
        } } })).expect("shape");
        assert!(parse_table_query(&root, &lookups).is_ok(), "{:?}", column.path);
    }
}
