//! `SnvLookups` (`TASK-022`): every lookup equals what a scan of the raw data gives.
use crate::common::FixtureBuilder;
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;
use VariantFilter::Domain::{ Chromosome, SnvDataset, SnvLookups };

struct Family {
    dataset: SnvDataset,
    index: Uuid,
    father: Uuid,
    shared_index: Uuid,
    shared_father: Uuid,
    same_coordinates_index: Uuid,
    other_coordinates_index: Uuid,
}

/// The father carries the index variant at 100, and the index carries a second variant id
/// with the coordinates of the first one (a repeated call) and one at 300.
fn family() -> Family {
    let mut builder = FixtureBuilder::default();
    let (index, index_analysis) = builder.add_patient_with_analysis();
    let (father, father_analysis) = builder.add_patient_with_analysis();
    let shared = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let shared_index = builder.add_occurrence(shared, index_analysis, "het", &[("hugo_symbol", "GENE1")]);
    let shared_father = builder.add_occurrence(shared, father_analysis, "het", &[]);
    let same_coordinates = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let same_coordinates_index = builder.add_occurrence(same_coordinates, index_analysis, "hom", &[]);
    let other = builder.add_variant(Chromosome::Seven, 300, "C", "T");
    let other_coordinates_index = builder.add_occurrence(other, index_analysis, "het", &[("impact_severity", "HIGH")]);
    Family {
        dataset: builder.build(),
        index,
        father,
        shared_index,
        shared_father,
        same_coordinates_index,
        other_coordinates_index,
    }
}

fn variant_of(dataset: &SnvDataset, occurrence_id: Uuid) -> Uuid {
    dataset.raw_data.analysis_specific_variants[&occurrence_id].variant_id
}

#[test]
fn a_variant_resolves_to_its_simple_variant() {
    let family = family();
    let lookups = SnvLookups::build(&family.dataset);
    for simple_variant in family.dataset.raw_data.simple_variants.values() {
        assert_eq!(lookups.simple_variant_id(&simple_variant.variant_id), Some(simple_variant.id));
    }
    assert_eq!(lookups.simple_variant_id(&Uuid::from_u128(u128::MAX)), None);
}

#[test]
fn variants_with_the_same_alleles_share_a_class() {
    let family = family();
    let lookups = SnvLookups::build(&family.dataset);
    let class = |occurrence| lookups.class_of(&variant_of(&family.dataset, occurrence)).expect("class");
    assert_eq!(class(family.shared_index), class(family.same_coordinates_index));
    assert_eq!(class(family.shared_index), class(family.shared_father));
    assert_ne!(class(family.shared_index), class(family.other_coordinates_index));
}

#[test]
fn the_parent_occurrence_is_found_by_class() {
    let family = family();
    let lookups = SnvLookups::build(&family.dataset);
    let class = lookups.class_of(&variant_of(&family.dataset, family.shared_index)).unwrap();
    let other = lookups.class_of(&variant_of(&family.dataset, family.other_coordinates_index)).unwrap();
    assert_eq!(lookups.occurrence_of(&family.father, class), Some(family.shared_father));
    assert_eq!(lookups.occurrence_of(&family.father, other), None);
    assert_eq!(lookups.occurrence_of(&Uuid::from_u128(u128::MAX), class), None);
    let all: BTreeSet<Uuid> = lookups.occurrences_of_patient(&family.father).collect();
    assert_eq!(all, BTreeSet::from([family.shared_father]));
}

#[test]
fn a_patient_lists_the_variants_it_carries_with_the_first_occurrence() {
    let family = family();
    let lookups = SnvLookups::build(&family.dataset);
    let carried: BTreeSet<(Uuid, Uuid)> = lookups.carried_by(&family.index).iter().copied().collect();
    let expected: BTreeSet<(Uuid, Uuid)> = [
        family.shared_index,
        family.same_coordinates_index,
        family.other_coordinates_index,
    ]
        .into_iter()
        .map(|occurrence| (variant_of(&family.dataset, occurrence), occurrence))
        .collect();
    assert_eq!(carried, expected);
    assert!(lookups.carried_by(&Uuid::from_u128(u128::MAX)).is_empty());
}

/// The annotation keys of every occurrence and the distinct names equal a scan of the tables.
fn assert_matches_scan(dataset: &SnvDataset, lookups: &SnvLookups) {
    let raw = &dataset.raw_data;
    let mut expected: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for key in raw.annotation_maps.keys() {
        expected.entry(key.analysis_specific_variant_id).or_default().push(key.annotation_id);
    }
    for occurrence_id in raw.analysis_specific_variants.keys() {
        let mut want = expected.remove(occurrence_id).unwrap_or_default();
        want.sort_unstable();
        let got: Vec<Uuid> = lookups
            .annotation_keys(occurrence_id)
            .iter()
            .map(|key| key.annotation_id)
            .collect();
        assert_eq!(got, want, "annotations of {occurrence_id}");
    }
    let names: BTreeSet<String> = raw.annotations.values().map(|a| a.annotation_name.clone()).collect();
    assert_eq!(lookups.annotation_names(), &names);
}

#[test]
fn the_annotations_of_an_occurrence_and_the_names_equal_a_scan() {
    let family = family();
    let lookups = SnvLookups::build(&family.dataset);
    assert_matches_scan(&family.dataset, &lookups);
    assert!(lookups.annotation_names().contains("hugo_symbol"));
    assert_eq!(lookups.annotation_keys(&family.shared_index).len(), 2);
    assert!(lookups.annotation_keys(&Uuid::from_u128(u128::MAX)).is_empty());
}

#[test]
fn the_lookups_of_generated_trio_data_equal_a_scan() {
    use crate::trio_generator::{ TrioParameters, generate_trio };
    let trio = generate_trio(TrioParameters::new(300));
    let dataset = SnvDataset::try_from_raw_data(trio.raw).expect("generated data are valid");
    let lookups = SnvLookups::build(&dataset);
    assert_matches_scan(&dataset, &lookups);
    for patient in [trio.index, trio.father, trio.mother] {
        let expected: BTreeSet<(Uuid, Uuid)> = dataset.variant_map.by_variant
            .iter()
            .filter_map(|(variant, patients)| Some((*variant, *patients.get(&patient)?.first()?)))
            .collect();
        let carried: BTreeSet<(Uuid, Uuid)> = lookups.carried_by(&patient).iter().copied().collect();
        assert_eq!(carried, expected);
    }
}

#[test]
fn the_estimate_grows_with_the_data() {
    let small = SnvDataset::try_from_raw_data(Default::default()).unwrap();
    let family = family();
    assert!(SnvLookups::build(&family.dataset).estimated_bytes() > SnvLookups::build(&small).estimated_bytes());
}
