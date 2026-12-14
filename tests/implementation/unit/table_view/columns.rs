//! Column access: the values of a column for a row (a variant), the tests of a column filter, and the
//! sort keys.
use crate::{ col, common::FixtureBuilder, filter_query, parse };
use std::cmp::Ordering;
use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ Column, Key, Reader, SortDirection, Value, Values },
    Domain::{ Annotation::AnnotationKind, Chromosome, SnvDataset, SnvLookups },
};

struct Data {
    dataset: SnvDataset,
    lookups: SnvLookups,
    first: Uuid,
    second: Uuid,
    bare: Uuid,
}

/// Three rows (variants): chromosome 7 with annotations, the mitochondrial genome with different
/// annotations, and chromosome X with nothing but the zygosity.
fn data() -> Data {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let v1 = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_occurrence(
        v1,
        analysis,
        "het",
        &[("n_alt_count", " 12 "), ("sequence_ontology", "Missense_Variant"), ("is_flag", "1"), ("score", "0.25"), ("note", "   ")]
    );
    let v2 = builder.add_variant(Chromosome::MT, 5, "C", "T");
    builder.add_occurrence(
        v2,
        analysis,
        "hom",
        &[("n_alt_count", "3"), ("sequence_ontology", "stop_gained"), ("is_flag", "false"), ("score", "high")]
    );
    let v3 = builder.add_variant(Chromosome::X, 7, "G", "GA");
    builder.add_occurrence(v3, analysis, "het", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    Data { dataset, lookups, first: v1, second: v2, bare: v3 }
}

/// The annotation column `name` of the first patient (a specific name) or the general column.
fn annotation(name: &str, kind: AnnotationKind) -> Column {
    let name = name.to_owned();
    if crate::common::test_patient_specific().is_specific(&name) {
        Column::Specific { patient: Uuid::from_u128(1), name, kind }
    } else {
        Column::General { name, kind }
    }
}

/// The one value of a column, or `Missing`; several values are a test mistake here.
fn value<'a>(reader: &Reader<'a>, column: &Column, row: &Uuid) -> Value<'a> {
    match reader.values(column, row) {
        Values::None => Value::Missing,
        Values::One(value) => value,
        Values::Many(_) => panic!("the column has several values"),
    }
}

#[test]
fn built_in_columns_come_from_the_simple_variant() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    assert_eq!(value(&reader, &Column::Chromosome, &data.first), Value::Chromosome(Chromosome::Seven));
    assert_eq!(value(&reader, &Column::Chromosome, &data.second), Value::Chromosome(Chromosome::MT));
    assert_eq!(value(&reader, &Column::StartPosition, &data.first), Value::Number(100.0));
    assert_eq!(value(&reader, &Column::EndPosition, &data.second), Value::Number(5.0));
    assert_eq!(value(&reader, &Column::ReferenceAllele, &data.bare), Value::Text("G"));
    assert_eq!(value(&reader, &Column::AltAllele, &data.bare), Value::Text("GA"));
}

#[test]
fn an_annotation_is_read_as_its_raw_text_and_a_missing_one_is_missing() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    let score = annotation("score", AnnotationKind::String);
    assert_eq!(value(&reader, &score, &data.first), Value::Text("0.25"));
    assert_eq!(value(&reader, &score, &data.bare), Value::Missing);
    assert_eq!(value(&reader, &annotation("n_alt_count", AnnotationKind::Integer), &data.first), Value::Text(" 12 "));
}

#[test]
fn a_value_that_is_not_in_the_dataset_is_missing() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    assert_eq!(value(&reader, &Column::Chromosome, &Uuid::from_u128(u128::MAX)), Value::Missing);
}

fn kept(data: &Data, column: &serde_json::Value, expression: &str) -> Vec<Uuid> {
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
    assert_eq!(kept(&data, &col("n_alt_count"), "greaterThanOrEqual+10"), vec![data.first]);
    assert_eq!(kept(&data, &col("n_alt_count"), "lessThan+10"), vec![data.second]);
    assert_eq!(kept(&data, &col("n_alt_count"), "equals+12"), vec![data.first]);
    assert_eq!(kept(&data, &col("n_alt_count"), "notEqual+12"), vec![data.second]);
    // "high" is not a number: it matches no number test, and a missing value matches none either.
    assert_eq!(kept(&data, &col("score"), "lessThan+1"), vec![data.first]);
    assert_eq!(kept(&data, &col("start_position"), "greaterThan+6"), vec![data.first, data.bare]);
    assert_eq!(kept(&data, &col("n_alt_count"), "greaterThanOrEqual+3+AND+lessThanOrEqual+5"), vec![data.second]);
    assert_eq!(kept(&data, &col("n_alt_count"), "equals+3+OR+equals+12"), vec![data.first, data.second]);
}

#[test]
fn text_tests_ignore_ascii_case() {
    let data = data();
    assert_eq!(kept(&data, &col("sequence_ontology"), "contains+MISSENSE"), vec![data.first]);
    assert_eq!(kept(&data, &col("sequence_ontology"), "startsWith+stop"), vec![data.second]);
    assert_eq!(kept(&data, &col("sequence_ontology"), "endsWith+_VARIANT"), vec![data.first]);
    assert_eq!(kept(&data, &col("sequence_ontology"), "equals+stop_GAINED"), vec![data.second]);
    // notContains and notEqual do not match an occurrence without a value.
    assert_eq!(kept(&data, &col("sequence_ontology"), "notContains+stop"), vec![data.first]);
    assert_eq!(kept(&data, &col("sequence_ontology"), "notEqual+stop_gained"), vec![data.first]);
    assert_eq!(kept(&data, &col("chromosome"), "equals+mt"), vec![data.second]);
    assert_eq!(kept(&data, &col("alt_allele"), "startsWith+g"), vec![data.first, data.bare]);
}

#[test]
fn boolean_tests_accept_true_false_one_and_zero() {
    let data = data();
    assert_eq!(kept(&data, &col("is_flag"), "equals+true"), vec![data.first]);
    assert_eq!(kept(&data, &col("is_flag"), "equals+false"), vec![data.second]);
    assert_eq!(kept(&data, &col("is_flag"), "notEqual+true"), vec![data.second]);
}

#[test]
fn blank_means_missing_or_only_white_space() {
    let data = data();
    assert_eq!(kept(&data, &col("note"), "blank"), vec![data.first, data.second, data.bare]);
    assert_eq!(kept(&data, &col("note"), "notBlank"), Vec::<Uuid>::new());
    assert_eq!(kept(&data, &col("score"), "blank"), vec![data.bare]);
    assert_eq!(kept(&data, &col("score"), "notBlank"), vec![data.first, data.second]);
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
fn a_patient_specific_column_reads_the_value_of_that_patient_for_the_row() {
    let mut builder = FixtureBuilder::default();
    let (index_patient, index_analysis) = builder.add_patient_with_analysis();
    let (father_patient, father_analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_occurrence(variant, index_analysis, "het", &[("t_alt_count", "11")]);
    builder.add_occurrence(variant, father_analysis, "hom", &[("t_alt_count", "22")]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    let reader = Reader::new(&dataset.raw_data, &lookups);
    let of = |patient, name: &str, kind| Column::Specific { patient, name: name.to_owned(), kind };
    let index = of(index_patient, "t_alt_count", AnnotationKind::Integer);
    let father = of(father_patient, "t_alt_count", AnnotationKind::Integer);
    assert!(matches!(value(&reader, &index, &variant), Value::Text("11")));
    assert!(matches!(value(&reader, &father, &variant), Value::Text("22")));
    let zygosity = |patient| of(patient, "zygosity", AnnotationKind::Zygosity);
    assert!(matches!(value(&reader, &zygosity(index_patient), &variant), Value::Text("het")));
    assert!(matches!(value(&reader, &zygosity(father_patient), &variant), Value::Text("hom")));
    // A patient that does not carry the variant has no value.
    assert_eq!(value(&reader, &of(Uuid::from_u128(999), "zygosity", AnnotationKind::Zygosity), &variant), Value::Missing);
}

/// A variant with two consequence terms (a general annotation with two values) and one without.
fn multi_valued() -> (SnvDataset, SnvLookups, Uuid, Uuid, Uuid) {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let two = builder.add_variant(Chromosome::One, 1, "A", "G");
    let occurrence = builder.add_occurrence(two, analysis, "het", &[("sequence_ontology", "stop_gained")]);
    builder.add_annotation(occurrence, "sequence_ontology", "missense_variant");
    let one = builder.add_variant(Chromosome::One, 2, "A", "G");
    builder.add_occurrence(one, analysis, "het", &[("sequence_ontology", "synonymous_variant")]);
    let none = builder.add_variant(Chromosome::One, 3, "A", "G");
    builder.add_occurrence(none, analysis, "het", &[]);
    let dataset = builder.build();
    let lookups = crate::common::build_lookups(&dataset);
    (dataset, lookups, two, one, none)
}

#[test]
fn a_test_on_a_cell_with_several_values_passes_when_one_value_passes() {
    let (dataset, lookups, two, one, none) = multi_valued();
    let reader = Reader::new(&dataset.raw_data, &lookups);
    let kept = |expression: &str| -> Vec<Uuid> {
        let query = parse(filter_query(&col("sequence_ontology"), expression), &lookups).expect("valid query");
        [two, one, none].into_iter().filter(|row| reader.matches(&query.filters[0], row)).collect()
    };
    assert_eq!(kept("equals+missense_variant"), vec![two]);
    assert_eq!(kept("equals+stop_gained"), vec![two]);
    assert_eq!(kept("contains+variant"), vec![two, one]);
    assert_eq!(kept("startsWith+syn"), vec![one]);
    assert_eq!(kept("blank"), vec![none]);
    assert_eq!(kept("notBlank"), vec![two, one]);
}

#[test]
fn the_sort_key_of_a_cell_with_several_values_is_its_values_in_alphabetical_order() {
    let (dataset, lookups, two, one, none) = multi_valued();
    let reader = Reader::new(&dataset.raw_data, &lookups);
    let column = annotation("sequence_ontology", AnnotationKind::String);
    assert_eq!(reader.key(&column, &two), Key::Text("missense_variant, stop_gained".into()));
    assert_eq!(reader.key(&column, &one), Key::Text("synonymous_variant".into()));
    assert_eq!(reader.key(&column, &none), Key::Missing);
    assert_eq!(reader.key(&column, &two).compare(&reader.key(&column, &one), SortDirection::Asc), Ordering::Less);
}

#[test]
fn the_variant_type_is_a_text_column_that_reads_like_the_raw_data() {
    let data = data();
    let reader = Reader::new(&data.dataset.raw_data, &data.lookups);
    assert_eq!(value(&reader, &Column::VariantType, &data.first), Value::Text("germline"));
    assert_eq!(kept(&data, &col("variant_type"), "equals+germline"), vec![data.first, data.second, data.bare]);
    assert_eq!(kept(&data, &col("variant_type"), "equals+somatic"), Vec::<Uuid>::new());
    assert_eq!(
        reader.key(&Column::VariantType, &data.first),
        Key::Text(std::borrow::Cow::Borrowed("germline"))
    );
}
