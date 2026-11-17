//! `ParentIndex`: the occurrences of the declared parents, found by the SNV identity.
use crate::common::FixtureBuilder;
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::ParentIndex,
    Domain::{ Chromosome, Moi::SnvKey, SnvDataset },
};

struct Family {
    dataset: SnvDataset,
    father: Uuid,
    mother: Uuid,
    father_occurrence: Uuid,
}

/// The father carries a variant at 100 (the index would carry the same one), and a variant at
/// 200 that has a different variant id than the one of the index but the same coordinates.
fn family() -> Family {
    let mut builder = FixtureBuilder::default();
    let (_, _index_analysis) = builder.add_patient_with_analysis();
    let (father, father_analysis) = builder.add_patient_with_analysis();
    let (mother, mother_analysis) = builder.add_patient_with_analysis();
    let shared = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let father_occurrence = builder.add_occurrence(shared, father_analysis, "het", &[]);
    builder.add_occurrence(shared, mother_analysis, "het", &[]);
    let same_coordinates = builder.add_variant(Chromosome::Seven, 200, "C", "T");
    builder.add_occurrence(same_coordinates, father_analysis, "hom", &[]);
    Family { dataset: builder.build(), father, mother, father_occurrence }
}

fn key_at<'a>(dataset: &'a SnvDataset, position: i64) -> SnvKey<'a> {
    let variant = dataset.raw_data.simple_variants
        .values()
        .find(|variant| variant.start_position == position)
        .expect("variant at position");
    SnvKey::from_variant(variant)
}

#[test]
fn a_declared_parent_is_found_by_the_snv_identity() {
    let family = family();
    let index = ParentIndex::build(&family.dataset, [family.father]);
    assert_eq!(index.occurrence(&family.father, &key_at(&family.dataset, 100)), Some(family.father_occurrence));
    assert!(index.occurrence(&family.father, &key_at(&family.dataset, 200)).is_some());
}

#[test]
fn a_variant_the_parent_does_not_carry_is_not_found() {
    let family = family();
    let index = ParentIndex::build(&family.dataset, [family.mother]);
    assert!(index.occurrence(&family.mother, &key_at(&family.dataset, 100)).is_some());
    assert!(index.occurrence(&family.mother, &key_at(&family.dataset, 200)).is_none());
}

#[test]
fn only_the_declared_parents_are_indexed() {
    let family = family();
    let index = ParentIndex::build(&family.dataset, [family.father]);
    assert!(index.occurrence(&family.mother, &key_at(&family.dataset, 100)).is_none());
    assert!(index.occurrence(&Uuid::from_u128(u128::MAX), &key_at(&family.dataset, 100)).is_none());
}

#[test]
fn no_declared_parent_means_an_empty_index() {
    let family = family();
    let index = ParentIndex::build(&family.dataset, []);
    assert_eq!(index.occurrences().count(), 0);
}

#[test]
fn all_occurrences_of_the_declared_parents_are_listed_for_the_projection() {
    let family = family();
    let index = ParentIndex::build(&family.dataset, [family.father, family.mother]);
    assert_eq!(index.occurrences().count(), 3);
}
