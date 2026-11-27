//! Column access: the value of a column for an occurrence, the tests of a column filter, and the
//! sort keys.
use crate::{ common::FixtureBuilder, filter_query, parse };
use std::cmp::Ordering;
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ Column, Key, Reader, SortDirection, Value },
    Domain::{ Annotation::AnnotationKind, Chromosome, SnvDataset, SnvLookups },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    first: Uuid,
    second: Uuid,
    bare: Uuid,
}

/// Three occurrences: chromosome 7 with annotations, the mitochondrial genome with different
/// annotations, and chromosome X with nothing but the zygosity.
fn data() -> Data {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let v1 = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let first = builder.add_occurrence(
        v1,
        analysis,
        "het",
        &[("n_alt_count", " 12 "), ("sequence_ontology", "Missense_Variant"), ("is_flag", "1"), ("score", "0.25"), ("note", "   ")]
    );
    let v2 = builder.add_variant(Chromosome::MT, 5, "C", "T");
    let second = builder.add_occurrence(
        v2,
        analysis,
        "hom",
        &[("n_alt_count", "3"), ("sequence_ontology", "stop_gained"), ("is_flag", "false"), ("score", "high")]
    );
    let v3 = builder.add_variant(Chromosome::X, 7, "G", "GA");
    let bare = builder.add_occurrence(v3, analysis, "het", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, first, second, bare }
}

fn annotation(name: &str, kind: AnnotationKind) -> Column {
    Column::Annotation { name: name.to_owned(), kind }
}

#[test]
fn built_in_columns_come_from_the_simple_variant() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    assert_eq!(reader.value(&Column::Chromosome, &data.first), Value::Chromosome(Chromosome::Seven));
    assert_eq!(reader.value(&Column::Chromosome, &data.second), Value::Chromosome(Chromosome::MT));
    assert_eq!(reader.value(&Column::StartPosition, &data.first), Value::Number(100.0));
    assert_eq!(reader.value(&Column::EndPosition, &data.second), Value::Number(5.0));
    assert_eq!(reader.value(&Column::ReferenceAllele, &data.bare), Value::Text("G"));
    assert_eq!(reader.value(&Column::AltAllele, &data.bare), Value::Text("GA"));
}

#[test]
fn an_annotation_is_read_as_its_raw_text_and_a_missing_one_is_missing() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    let score = annotation("score", AnnotationKind::String);
    assert_eq!(reader.value(&score, &data.first), Value::Text("0.25"));
    assert_eq!(reader.value(&score, &data.bare), Value::Missing);
    assert_eq!(reader.value(&annotation("n_alt_count", AnnotationKind::Integer), &data.first), Value::Text(" 12 "));
}

#[test]
fn a_value_that_is_not_in_the_dataset_is_missing() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    assert_eq!(reader.value(&Column::Chromosome, &Uuid::from_u128(u128::MAX)), Value::Missing);
}

fn kept(data: &Data, column: &str, expression: &str) -> Vec<Uuid> {
    let query = parse(filter_query(column, expression), &data.lookups).expect("valid query");
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    [data.first, data.second, data.bare]
        .into_iter()
        .filter(|id| reader.matches(&query.filters[0], id))
        .collect()
}

#[test]
fn number_tests_read_the_trimmed_text_as_a_number_and_unparsable_text_does_not_match() {
    let data = data();
    assert_eq!(kept(&data, "n_alt_count", "greaterThanOrEqual+10"), vec![data.first]);
    assert_eq!(kept(&data, "n_alt_count", "lessThan+10"), vec![data.second]);
    assert_eq!(kept(&data, "n_alt_count", "equals+12"), vec![data.first]);
    assert_eq!(kept(&data, "n_alt_count", "notEqual+12"), vec![data.second]);
    // "high" is not a number: it matches no number test, and a missing value matches none either.
    assert_eq!(kept(&data, "score", "lessThan+1"), vec![data.first]);
    assert_eq!(kept(&data, "start_position", "greaterThan+6"), vec![data.first, data.bare]);
    assert_eq!(kept(&data, "n_alt_count", "greaterThanOrEqual+3+AND+lessThanOrEqual+5"), vec![data.second]);
    assert_eq!(kept(&data, "n_alt_count", "equals+3+OR+equals+12"), vec![data.first, data.second]);
}

#[test]
fn text_tests_ignore_ascii_case() {
    let data = data();
    assert_eq!(kept(&data, "sequence_ontology", "contains+MISSENSE"), vec![data.first]);
    assert_eq!(kept(&data, "sequence_ontology", "startsWith+stop"), vec![data.second]);
    assert_eq!(kept(&data, "sequence_ontology", "endsWith+_VARIANT"), vec![data.first]);
    assert_eq!(kept(&data, "sequence_ontology", "equals+stop_GAINED"), vec![data.second]);
    // notContains and notEqual do not match an occurrence without a value.
    assert_eq!(kept(&data, "sequence_ontology", "notContains+stop"), vec![data.first]);
    assert_eq!(kept(&data, "sequence_ontology", "notEqual+stop_gained"), vec![data.first]);
    assert_eq!(kept(&data, "chromosome", "equals+mt"), vec![data.second]);
    assert_eq!(kept(&data, "alt_allele", "startsWith+g"), vec![data.first, data.bare]);
}

#[test]
fn boolean_tests_accept_true_false_one_and_zero() {
    let data = data();
    assert_eq!(kept(&data, "is_flag", "equals+true"), vec![data.first]);
    assert_eq!(kept(&data, "is_flag", "equals+false"), vec![data.second]);
    assert_eq!(kept(&data, "is_flag", "notEqual+true"), vec![data.second]);
}

#[test]
fn blank_means_missing_or_only_white_space() {
    let data = data();
    assert_eq!(kept(&data, "note", "blank"), vec![data.first, data.second, data.bare]);
    assert_eq!(kept(&data, "note", "notBlank"), Vec::<Uuid>::new());
    assert_eq!(kept(&data, "score", "blank"), vec![data.bare]);
    assert_eq!(kept(&data, "score", "notBlank"), vec![data.first, data.second]);
}

#[test]
fn keys_sort_numbers_as_numbers_and_missing_values_last() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    let column = annotation("n_alt_count", AnnotationKind::Integer);
    let key = |id| reader.key(&column, &id);
    assert_eq!(key(data.second).compare(&key(data.first), SortDirection::Asc), Ordering::Less);
    assert_eq!(key(data.second).compare(&key(data.first), SortDirection::Desc), Ordering::Greater);
    for direction in [SortDirection::Asc, SortDirection::Desc] {
        assert_eq!(key(data.first).compare(&key(data.bare), direction), Ordering::Less);
        assert_eq!(key(data.bare).compare(&key(data.first), direction), Ordering::Greater);
        assert_eq!(key(data.bare).compare(&key(data.bare), direction), Ordering::Equal);
    }
}

#[test]
fn the_chromosome_sorts_in_genome_order_with_the_mitochondrial_genome_last() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    let key = |id| reader.key(&Column::Chromosome, &id);
    assert_eq!(key(data.first).compare(&key(data.bare), SortDirection::Asc), Ordering::Less);
    assert_eq!(key(data.bare).compare(&key(data.second), SortDirection::Asc), Ordering::Less);
    assert_eq!(key(data.second).compare(&key(data.first), SortDirection::Desc), Ordering::Less);
    assert!(matches!(key(data.first), Key::Chromosome(Chromosome::Seven)));
}

#[test]
fn text_keys_compare_the_stored_text() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    let column = annotation("sequence_ontology", AnnotationKind::String);
    let first = reader.key(&column, &data.first);
    let second = reader.key(&column, &data.second);
    // "Missense_Variant" (capital M) sorts before "stop_gained" in plain text order.
    assert_eq!(first.compare(&second, SortDirection::Asc), Ordering::Less);
}

#[test]
fn a_patient_specific_column_reads_the_value_of_the_occurrence_s_own_patient() {
    let mut builder = FixtureBuilder::default();
    let (_, index_analysis) = builder.add_patient_with_analysis();
    let (_, father_analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let index = builder.add_occurrence(variant, index_analysis, "het", &[("t_alt_count", "11")]);
    let father = builder.add_occurrence(variant, father_analysis, "hom", &[("t_alt_count", "22")]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let reader = Reader::new(&dataset.raw_data, &lookups);
    let column = annotation("t_alt_count", AnnotationKind::Integer);
    assert!(matches!(reader.value(&column, &index), Value::Text("11")));
    assert!(matches!(reader.value(&column, &father), Value::Text("22")));
    let zygosity = annotation("zygosity", AnnotationKind::Zygosity);
    assert!(matches!(reader.value(&zygosity, &index), Value::Text("het")));
    assert!(matches!(reader.value(&zygosity, &father), Value::Text("hom")));
}
