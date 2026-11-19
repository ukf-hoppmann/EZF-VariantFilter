//! The two forms of the annotation interpretation agree, and `SnvKey` borrows instead of copying.
#[path = "../../helpers/filter_fixtures.rs"]
#[allow(dead_code)]
mod common;

use common::FixtureBuilder;
use std::collections::HashSet;
use uuid::Uuid;
use VariantFilter::Domain::{
    Annotation::{ TypedValueRef, interpret_annotation_ref },
    Chromosome,
    Moi::{ SnvKey, snv_matches },
    TypedAnnotationValue,
    Zygosity,
    interpret_annotation,
};

const SAMPLES: &[(&str, &str)] = &[
    ("zygosity", "het"),
    ("zygosity", " HOM "),
    ("zygosity", "Loh"),
    ("zygosity", "unk"),
    ("zygosity", "mosaic"),
    ("zygosity", ""),
    ("t_ref_count", "12"),
    ("t_alt_count", " 7 "),
    ("n_ref_count", "-3"),
    ("n_alt_count", "x"),
    ("t_ref_count", ""),
    ("is_flag", "TRUE"),
    ("is_oncogene", "1"),
    ("is_hotspot", " 0 "),
    ("is_tumorsuppressor", "False"),
    ("is_gene_positive_list", "maybe"),
    ("hugo_symbol", "BRCA1"),
    ("hugo_symbol", " BRCA1 "),
    ("hugo_symbol", ""),
    ("sequence_ontology", "stop_gained"),
    ("some_unknown_column", "anything"),
];

#[test]
fn the_owning_interpretation_is_the_borrowing_one_made_owned() {
    for (name, raw) in SAMPLES {
        let owned = interpret_annotation(Uuid::nil(), name, raw).interpreted_value;
        let borrowed = interpret_annotation_ref(name, raw).map(TypedValueRef::to_owned_value);
        assert_eq!(owned, borrowed, "{name} = {raw:?}");
    }
}

#[test]
fn the_borrowing_interpretation_gives_the_expected_values() {
    assert_eq!(interpret_annotation_ref("zygosity", " HOM "), Some(TypedValueRef::Zygosity(Zygosity::Hom)));
    assert_eq!(interpret_annotation_ref("zygosity", "mosaic"), None);
    assert_eq!(interpret_annotation_ref("t_alt_count", " 7 "), Some(TypedValueRef::Integer(7)));
    assert_eq!(interpret_annotation_ref("n_alt_count", "x"), None);
    assert_eq!(interpret_annotation_ref("is_flag", "TRUE"), Some(TypedValueRef::Boolean(true)));
    assert_eq!(interpret_annotation_ref("is_flag", "maybe"), None);
    // Text keeps the raw value byte for byte, including spaces.
    assert_eq!(interpret_annotation_ref("hugo_symbol", " BRCA1 "), Some(TypedValueRef::Text(" BRCA1 ")));
}

#[test]
fn the_owned_form_of_a_text_value_is_a_string() {
    assert_eq!(
        TypedValueRef::Text("TP53").to_owned_value(),
        TypedAnnotationValue::String("TP53".to_owned())
    );
}

fn variants() -> Vec<VariantFilter::Domain::SimpleVariantRecord> {
    let mut builder = FixtureBuilder::default();
    builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_variant(Chromosome::Seven, 100, "A", "T");
    builder.add_variant(Chromosome::Eight, 100, "A", "G");
    builder.add_variant(Chromosome::Seven, 101, "A", "G");
    let dataset = builder.build();
    let mut records: Vec<_> = dataset.raw_data.simple_variants.values().cloned().collect();
    records.sort_by_key(|record| record.id);
    records
}

#[test]
fn two_snvs_match_only_when_all_four_fields_are_equal() {
    let records = variants();
    assert!(snv_matches(&records[0], &records[1]));
    for other in &records[2..] {
        assert!(!snv_matches(&records[0], other));
    }
}

#[test]
fn keys_can_be_used_in_a_hash_set() {
    let records = variants();
    let keys: HashSet<SnvKey<'_>> = records.iter().map(SnvKey::from_variant).collect();
    assert_eq!(keys.len(), 4);
    assert!(keys.contains(&SnvKey::from_variant(&records[1])));
}

#[test]
fn a_key_borrows_the_alleles_of_the_variant() {
    let records = variants();
    let key = SnvKey::from_variant(&records[0]);
    assert!(std::ptr::eq(key.reference_allele.as_ptr(), records[0].reference_allele.as_ptr()));
    assert!(std::ptr::eq(key.alt_allele.as_ptr(), records[0].alt_allele.as_ptr()));
    assert_eq!(key.position, 100);
    assert_eq!(key.chromosome, Chromosome::Seven);
}

#[test]
fn chromosomes_are_ordered_like_a_genome_listing() {
    let ordered = [
        Chromosome::One,
        Chromosome::Two,
        Chromosome::Nine,
        Chromosome::Ten,
        Chromosome::Twenty,
        Chromosome::TwentyTwo,
        Chromosome::X,
        Chromosome::Y,
        Chromosome::MT,
    ];
    for pair in ordered.windows(2) {
        assert!(pair[0] < pair[1], "{:?} must come before {:?}", pair[0], pair[1]);
    }
}

#[test]
fn the_mitochondrial_genome_is_read_and_written_as_mt_and_every_chromosome_has_its_label() {
    let mt: Chromosome = serde_json::from_str("\"MT\"").expect("MT is a chromosome");
    assert_eq!(mt, Chromosome::MT);
    assert_eq!(serde_json::to_string(&Chromosome::MT).expect("serializes"), "\"MT\"");
    for chromosome in [Chromosome::One, Chromosome::Ten, Chromosome::TwentyTwo, Chromosome::X, Chromosome::Y, Chromosome::MT] {
        let written = serde_json::to_string(&chromosome).expect("serializes");
        assert_eq!(written, format!("\"{}\"", chromosome.label()));
    }
}
