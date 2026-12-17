//! `SnvRawData::validate` accepts exactly one simple variant per variant that has occurrences
//! and reports the count otherwise.

#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;

use common::FixtureBuilder;
use uuid::Uuid;
use VariantFilter::Domain::{ Chromosome, SnvModelError, SnvRawData };

fn valid_raw_data() -> (SnvRawData, Uuid) {
    let mut builder = FixtureBuilder::default();
    let (_, analysis_id) = builder.add_patient_with_analysis();
    let variant_id = builder.add_variant(Chromosome::One, 100, "A", "G");
    builder.add_occurrence(variant_id, analysis_id, "het", &[]);
    (builder.build().raw_data, variant_id)
}

fn simple_variant_count_error(raw: &SnvRawData) -> Option<(Uuid, usize)> {
    match raw.validate() {
        Err(SnvModelError::InvalidSimpleVariantCount { variant_id, count }) =>
            Some((variant_id, count)),
        _ => None,
    }
}

#[test]
fn one_simple_variant_per_variant_is_valid() {
    let (raw, _) = valid_raw_data();
    assert!(raw.validate().is_ok());
}

#[test]
fn a_variant_without_simple_variant_reports_count_zero() {
    let (mut raw, variant_id) = valid_raw_data();
    raw.simple_variants.clear();
    assert_eq!(simple_variant_count_error(&raw), Some((variant_id, 0)));
}

#[test]
fn a_variant_with_two_simple_variants_reports_count_two() {
    let (mut raw, variant_id) = valid_raw_data();
    let mut copy = raw.simple_variants.values().next().expect("one simple variant").clone();
    copy.id = Uuid::from_u128(u128::MAX);
    raw.simple_variants.insert(copy.id, copy);
    assert_eq!(simple_variant_count_error(&raw), Some((variant_id, 2)));
}

#[test]
fn a_variant_without_occurrences_may_have_any_number_of_simple_variants() {
    let (mut raw, _) = valid_raw_data();
    let mut orphan = raw.simple_variants.values().next().expect("one simple variant").clone();
    orphan.id = Uuid::from_u128(u128::MAX - 1);
    orphan.variant_id = Uuid::from_u128(u128::MAX - 2);
    let mut second = orphan.clone();
    second.id = Uuid::from_u128(u128::MAX - 3);
    raw.simple_variants.insert(orphan.id, orphan);
    raw.simple_variants.insert(second.id, second);
    assert!(raw.validate().is_ok());
}
