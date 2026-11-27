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
    let lookups = crate::common::build_lookups(&family.dataset);
    for simple_variant in family.dataset.raw_data.simple_variants.values() {
        assert_eq!(lookups.simple_variant_id(&simple_variant.variant_id), Some(simple_variant.id));
    }
    assert_eq!(lookups.simple_variant_id(&Uuid::from_u128(u128::MAX)), None);
}

#[test]
fn variants_with_the_same_alleles_share_a_class() {
    let family = family();
    let lookups = crate::common::build_lookups(&family.dataset);
    let class = |occurrence| lookups.class_of(&variant_of(&family.dataset, occurrence)).expect("class");
    assert_eq!(class(family.shared_index), class(family.same_coordinates_index));
    assert_eq!(class(family.shared_index), class(family.shared_father));
    assert_ne!(class(family.shared_index), class(family.other_coordinates_index));
}

#[test]
fn the_parent_occurrence_is_found_by_class() {
    let family = family();
    let lookups = crate::common::build_lookups(&family.dataset);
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
    let lookups = crate::common::build_lookups(&family.dataset);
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

/// The annotation keys of every first occurrence and the distinct names equal a scan of the
/// tables: the patient-specific ones of the occurrence plus the general ones of the variant
/// (the union over the first occurrences of every patient).
fn assert_matches_scan(dataset: &SnvDataset, lookups: &SnvLookups) {
    let raw = &dataset.raw_data;
    let specific = crate::common::test_patient_specific();
    let mut by_occurrence: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for key in raw.annotation_maps.keys() {
        by_occurrence.entry(key.analysis_specific_variant_id).or_default().push(key.annotation_id);
    }
    let mut general: HashMap<Uuid, BTreeSet<Uuid>> = HashMap::new();
    for (variant_id, patients) in &dataset.variant_map.by_variant {
        for occurrences in patients.values() {
            let first = occurrences[0];
            for id in by_occurrence.get(&first).into_iter().flatten() {
                if !specific.is_specific(&raw.annotations[id].annotation_name) {
                    general.entry(*variant_id).or_default().insert(*id);
                }
            }
        }
    }
    for (variant_id, patients) in &dataset.variant_map.by_variant {
        for occurrences in patients.values() {
            let first = occurrences[0];
            let mut want: Vec<Uuid> = by_occurrence
                .get(&first)
                .into_iter()
                .flatten()
                .copied()
                .filter(|id| specific.is_specific(&raw.annotations[id].annotation_name))
                .collect();
            want.sort_unstable();
            want.extend(general.get(variant_id).into_iter().flatten().copied());
            let got: Vec<Uuid> = lookups.annotation_ids(&first).collect();
            assert_eq!(got, want, "annotations of {first}");
        }
    }
    let names: BTreeSet<String> = raw.annotations.values().map(|a| a.annotation_name.clone()).collect();
    assert_eq!(lookups.annotation_names(), &names);
}

#[test]
fn the_annotations_of_an_occurrence_and_the_names_equal_a_scan() {
    let family = family();
    let lookups = crate::common::build_lookups(&family.dataset);
    assert_matches_scan(&family.dataset, &lookups);
    assert!(lookups.annotation_names().contains("hugo_symbol"));
    assert_eq!(lookups.annotation_ids(&family.shared_index).count(), 2);
    assert_eq!(lookups.annotation_ids(&Uuid::from_u128(u128::MAX)).count(), 0);
}

#[test]
fn the_lookups_of_generated_trio_data_equal_a_scan() {
    use crate::trio_generator::{ TrioParameters, generate_trio };
    let trio = generate_trio(TrioParameters::new(300));
    let dataset = SnvDataset::try_from_raw_data(trio.raw).expect("generated data are valid");
    let lookups = crate::common::build_lookups(&dataset);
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


// `TASK-045`: the general annotations once per variant, the patient-specific ones per patient.

use VariantFilter::Domain::{ PatientSpecificNames, SnvModelError };

fn names(list: &[&str]) -> PatientSpecificNames {
    PatientSpecificNames::new(list.iter().map(|entry| (*entry).to_owned()).collect()).expect("valid names")
}

struct Trio {
    dataset: SnvDataset,
    index: Uuid,
    father: Uuid,
    mother: Uuid,
    variant: Uuid,
    occurrence_of: HashMap<Uuid, Uuid>,
}

/// Three patients carry one variant. The general annotation `hugo_symbol` has the same value in
/// all three; the zygosity and `t_alt_count` differ. `omim` is only given to the patients in
/// `omim`, as `(value)` per patient.
fn trio(omim: [&str; 3]) -> Trio {
    let mut builder = FixtureBuilder::default();
    let mut patients = Vec::new();
    for _ in 0..3 {
        patients.push(builder.add_patient_with_analysis());
    }
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let mut occurrence_of = HashMap::new();
    let zygosities = ["het", "hom", "het"];
    let counts = ["10", "20", "30"];
    for (position, (patient, analysis)) in patients.iter().enumerate() {
        let occurrence = builder.add_occurrence(variant, *analysis, zygosities[position], &[]);
        builder.add_shared_annotation(occurrence, "hugo_symbol", "GENE1");
        builder.add_shared_annotation(occurrence, "t_alt_count", counts[position]);
        if !omim[position].is_empty() {
            builder.add_shared_annotation(occurrence, "omim", omim[position]);
        }
        occurrence_of.insert(*patient, occurrence);
    }
    Trio {
        dataset: builder.build(),
        index: patients[0].0,
        father: patients[1].0,
        mother: patients[2].0,
        variant,
        occurrence_of,
    }
}

fn value<'a>(dataset: &'a SnvDataset, id: &Uuid) -> (&'a str, &'a str) {
    let annotation = &dataset.raw_data.annotations[id];
    (annotation.annotation_name.as_str(), annotation.annotation_value.as_str())
}

#[test]
fn a_general_annotation_that_all_patients_share_is_one_id_per_variant() {
    let trio = trio(["", "", ""]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&["zygosity", "t_*"])).expect("builds");
    let general = lookups.general_ids(&trio.variant);
    assert_eq!(general.len(), 1, "the three patients share one hugo_symbol record");
    assert_eq!(value(&trio.dataset, &general[0]), ("hugo_symbol", "GENE1"));
    assert_eq!(lookups.general_mismatches().0, 0);
}

#[test]
fn patient_specific_annotations_stay_with_their_patient() {
    let trio = trio(["", "", ""]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&["zygosity", "t_*"])).expect("builds");
    let expected = [(trio.index, "het", "10"), (trio.father, "hom", "20"), (trio.mother, "het", "30")];
    for (patient, zygosity, count) in expected {
        let found: HashMap<&str, &str> = lookups
            .specific_ids(&patient, &trio.variant)
            .iter()
            .map(|id| value(&trio.dataset, id))
            .collect();
        assert_eq!(found, HashMap::from([("zygosity", zygosity), ("t_alt_count", count)]));
    }
    assert!(lookups.specific_ids(&Uuid::from_u128(u128::MAX), &trio.variant).is_empty());
}

#[test]
fn the_annotations_of_an_occurrence_are_its_specific_ones_and_the_general_ones_of_its_variant() {
    let trio = trio(["", "", ""]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&["zygosity", "t_*"])).expect("builds");
    for (patient, occurrence) in &trio.occurrence_of {
        let found: Vec<(&str, &str)> = lookups
            .annotation_ids(occurrence)
            .map(|id| value(&trio.dataset, &id))
            .collect();
        assert_eq!(found.len(), 3, "zygosity, t_alt_count, hugo_symbol");
        assert_eq!(lookups.patient_and_variant_of(occurrence), Some((*patient, trio.variant)));
        assert!(found.contains(&("hugo_symbol", "GENE1")));
    }
}

#[test]
fn without_a_configured_name_nothing_is_kept_per_patient() {
    let trio = trio(["", "", ""]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&[])).expect("builds");
    assert!(lookups.specific_ids(&trio.index, &trio.variant).is_empty());
    let names_of_general: BTreeSet<&str> = lookups
        .general_ids(&trio.variant)
        .iter()
        .map(|id| value(&trio.dataset, id).0)
        .collect();
    assert_eq!(names_of_general, BTreeSet::from(["zygosity", "t_alt_count", "hugo_symbol"]));
}

#[test]
fn patients_with_different_values_of_a_general_annotation_are_a_mismatch() {
    let trio = trio(["OMIM:1", "OMIM:2", "OMIM:1"]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&["zygosity", "t_*"])).expect("builds");
    let omim: BTreeSet<&str> = lookups
        .general_ids(&trio.variant)
        .iter()
        .map(|id| value(&trio.dataset, id))
        .filter(|(name, _)| *name == "omim")
        .map(|(_, value)| value)
        .collect();
    assert_eq!(omim, BTreeSet::from(["OMIM:1", "OMIM:2"]), "the row shows every value");
    assert_eq!(lookups.general_mismatches(), (1, &[trio.variant][..]));
}

#[test]
fn a_patient_without_the_annotation_is_no_mismatch() {
    let trio = trio(["OMIM:1", "", "OMIM:1"]);
    let lookups = SnvLookups::build(&trio.dataset, &names(&["zygosity", "t_*"])).expect("builds");
    assert_eq!(lookups.general_mismatches().0, 0);
}

#[test]
fn a_general_annotation_may_have_several_values_at_one_occurrence() {
    let mut builder = FixtureBuilder::default();
    let (_, analysis_a) = builder.add_patient_with_analysis();
    let (_, analysis_b) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    for analysis in [analysis_a, analysis_b] {
        let occurrence = builder.add_occurrence(variant, analysis, "het", &[]);
        builder.add_shared_annotation(occurrence, "sequence_ontology", "missense_variant");
        builder.add_shared_annotation(occurrence, "sequence_ontology", "splice_region_variant");
    }
    let dataset = builder.build();
    let lookups = SnvLookups::build(&dataset, &names(&["zygosity"])).expect("several consequence terms are no error");
    assert_eq!(lookups.general_ids(&variant).len(), 2);
    assert_eq!(lookups.general_mismatches().0, 0, "both patients have the same set of terms");
}

#[test]
fn two_values_of_a_patient_specific_annotation_at_one_occurrence_are_an_error() {
    let mut builder = FixtureBuilder::default();
    let (_, analysis) = builder.add_patient_with_analysis();
    let variant = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    let occurrence = builder.add_occurrence(variant, analysis, "het", &[]);
    builder.add_annotation(occurrence, "zygosity", "hom");
    let dataset = builder.build();
    let error = SnvLookups::build(&dataset, &names(&["zygosity"])).expect_err("ambiguous");
    assert_eq!(
        error,
        SnvModelError::AmbiguousAnnotation { occurrence_id: occurrence, annotation_name: "zygosity".to_owned() }
    );
    let text = error.to_string();
    assert!(!text.contains("hom") && !text.contains("het"), "no values in the text: {text}");
    assert!(SnvLookups::build(&dataset, &names(&[])).is_ok(), "without the name it is a general annotation");
}

#[test]
fn the_mismatch_sample_is_limited_and_ordered() {
    let mut builder = FixtureBuilder::default();
    let (_, analysis_a) = builder.add_patient_with_analysis();
    let (_, analysis_b) = builder.add_patient_with_analysis();
    let mut variants = Vec::new();
    for position in 0..5 {
        let variant = builder.add_variant(Chromosome::Seven, 100 + position, "A", "G");
        let a = builder.add_occurrence(variant, analysis_a, "het", &[]);
        let b = builder.add_occurrence(variant, analysis_b, "het", &[]);
        builder.add_shared_annotation(a, "omim", "one");
        builder.add_shared_annotation(b, "omim", "two");
        variants.push(variant);
    }
    let dataset = builder.build();
    let lookups = SnvLookups::build(&dataset, &names(&["zygosity"])).expect("builds");
    variants.sort_unstable();
    assert_eq!(lookups.general_mismatches(), (5, &variants[..3]));
}
