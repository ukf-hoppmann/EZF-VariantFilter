//! Lookup data derived from a loaded dataset (`TASK-022`, rule R-CACHE-4).
//!
//! [`SnvLookups`] holds what every filter request needs and what does not depend on the filter
//! values: which variant belongs to which simple variant, which variants a patient carries, the
//! identity of an SNV across patients, the annotations of a variant (general ones, once per
//! variant) and of a patient's occurrence of it (patient-specific ones), and the distinct
//! annotation names. It is built once, when the dataset is loaded, and kept with the dataset in
//! the cache entry. It holds ids and small numbers only and borrows nothing, so it can live next
//! to the dataset in the same entry. A request reads it and never builds or changes it.
use super::{
    Annotation::PatientSpecificNames,
    Columns::{ Cell, SnvColumns },
    Dataset::SnvDataset,
    Error::SnvModelError,
    Moi::SnvKey,
};
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// The identity of an SNV across patients: chromosome, position, reference, and alternate allele
/// (`Moi::SnvKey`). Variants with the same identity share a class; the class is a small number,
/// so comparing two SNVs does not touch their alleles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnvClass(u32);

/// How many variant ids of the general-annotation mismatch are kept as examples.
pub const MISMATCH_SAMPLE: usize = 3;

/// How many annotation names of the values that do not fit their column type are kept.
pub const TYPE_MISMATCH_NAMES: usize = 5;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SnvLookups {
    /// `variant_id -> simple_variant_id`.
    simple_variant_of: HashMap<Uuid, Uuid>,
    /// `variant_id -> class`, for the variants that have a simple variant.
    class_of: HashMap<Uuid, SnvClass>,
    /// `patient_id -> [(variant_id, first occurrence)]`, for the variants that have a simple
    /// variant. The order is not defined.
    carried: HashMap<Uuid, Vec<(Uuid, Uuid)>>,
    /// `patient_id -> class -> first occurrence`.
    by_class: HashMap<Uuid, HashMap<SnvClass, Uuid>>,
    /// `variant_id -> general annotation ids`: the union of the general annotations of the first
    /// occurrences of the variant over all loaded patients, ordered by id and without doubles. An
    /// annotation is general when its name is not in the configured list of patient-specific
    /// names. The database holds one record per (name, value), so patients that agree share an id.
    general_of: HashMap<Uuid, Vec<Uuid>>,
    /// `(patient_id, variant_id) -> patient-specific annotation ids` of the patient's first
    /// occurrence of the variant, ordered by id.
    specific_of: HashMap<(Uuid, Uuid), Vec<Uuid>>,
    /// `occurrence_id -> (patient_id, variant_id)`, for the first occurrence of every variant of
    /// every patient.
    key_of: HashMap<Uuid, (Uuid, Uuid)>,
    /// How many variants have a general annotation whose set of values is not the same in every
    /// patient that has it, and the smallest ids of up to [`MISMATCH_SAMPLE`] of them.
    mismatch_count: usize,
    mismatch_sample: Vec<Uuid>,
    /// How many annotation values do not fit the type of their column (`Cell::of_annotation`), and
    /// up to [`TYPE_MISMATCH_NAMES`] of the names they belong to (`TASK-053`). Counted once, with
    /// the lookups, so a table page does not have to look.
    type_mismatch_count: usize,
    type_mismatch_names: Vec<String>,
    /// The distinct annotation names of the dataset.
    annotation_names: BTreeSet<String>,
    /// The distinct annotation names of the dataset that are general (not patient-specific).
    general_names: BTreeSet<String>,
    /// The distinct annotation names of the dataset that are patient-specific.
    specific_names: BTreeSet<String>,
    /// `class -> row`: the variant that stands for the SNV class in the table, the smallest
    /// `variant_id` of the class among the variants some patient carries.
    row_of_class: HashMap<SnvClass, Uuid>,
    /// Every row of the table (the values of `row_of_class`), ordered by id.
    rows: Vec<Uuid>,
    /// The patients that carry at least one variant, ordered by id.
    patients: Vec<Uuid>,
    /// The column definition of the table (`TASK-052`), built once with the rest.
    columns: SnvColumns,
}

impl SnvLookups {
    /// Builds the lookups of `dataset`: one pass over the simple variants, one over the variant
    /// map, one over the occurrences and their annotations, and one over the annotations. `specific` decides which
    /// annotations are kept per patient. Two different values of the same annotation name at one
    /// occurrence are an error (`SnvModelError::AmbiguousAnnotation`): the load fails and nothing
    /// is published.
    pub fn build(dataset: &SnvDataset, specific: &PatientSpecificNames) -> Result<Self, SnvModelError> {
        let raw = &dataset.raw_data;

        // The simple variant of a variant. If several exist, the one with the smallest id counts,
        // so the result does not depend on the hash order.
        let mut simple_variant_of: HashMap<Uuid, Uuid> = HashMap::with_capacity(raw.simple_variants.len());
        for simple_variant in raw.simple_variants.values() {
            simple_variant_of
                .entry(simple_variant.variant_id)
                .and_modify(|current| {
                    if simple_variant.id < *current {
                        *current = simple_variant.id;
                    }
                })
                .or_insert(simple_variant.id);
        }

        let mut classes: HashMap<SnvKey<'_>, SnvClass> = HashMap::new();
        let mut class_of: HashMap<Uuid, SnvClass> = HashMap::with_capacity(simple_variant_of.len());
        for (variant_id, simple_variant_id) in &simple_variant_of {
            let Some(simple_variant) = raw.simple_variants.get(simple_variant_id) else {
                continue;
            };
            let next = SnvClass(classes.len() as u32);
            let class = *classes.entry(SnvKey::from_variant(simple_variant)).or_insert(next);
            class_of.insert(*variant_id, class);
        }

        let mut carried: HashMap<Uuid, Vec<(Uuid, Uuid)>> = HashMap::new();
        let mut by_class: HashMap<Uuid, HashMap<SnvClass, Uuid>> = HashMap::new();
        for (variant_id, patients) in &dataset.variant_map.by_variant {
            let Some(&class) = class_of.get(variant_id) else {
                continue;
            };
            for (patient_id, occurrences) in patients {
                let Some(&first) = occurrences.first() else {
                    continue;
                };
                carried.entry(*patient_id).or_default().push((*variant_id, first));
                by_class
                    .entry(*patient_id)
                    .or_default()
                    .entry(class)
                    .and_modify(|current| {
                        if first < *current {
                            *current = first;
                        }
                    })
                    .or_insert(first);
            }
        }

        // The annotation ids of every occurrence, ordered by id. A patient-specific annotation
        // has one value per occurrence; a general one may have several (the consequence terms in
        // `sequence_ontology`).
        let mut ids_of_occurrence: HashMap<Uuid, Vec<Uuid>> = HashMap::with_capacity(
            raw.analysis_specific_variants.len()
        );
        for occurrence_id in raw.analysis_specific_variants.keys() {
            let ids = raw.occurrence_annotation_ids(occurrence_id);
            if !ids.is_empty() {
                ids_of_occurrence.insert(*occurrence_id, ids);
            }
        }
        for (occurrence_id, ids) in &mut ids_of_occurrence {
            let mut values_by_name: HashMap<&str, &str> = HashMap::new();
            for id in ids.iter() {
                let Some(annotation) = raw.annotations.get(id) else {
                    continue;
                };
                if !specific.is_specific(&annotation.annotation_name) {
                    continue;
                }
                let value = values_by_name
                    .entry(annotation.annotation_name.as_str())
                    .or_insert(annotation.annotation_value.as_str());
                if *value != annotation.annotation_value {
                    return Err(SnvModelError::AmbiguousAnnotation {
                        occurrence_id: *occurrence_id,
                        annotation_name: annotation.annotation_name.clone(),
                    });
                }
            }
        }

        let mut general_of: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        let mut specific_of: HashMap<(Uuid, Uuid), Vec<Uuid>> = HashMap::new();
        let mut key_of: HashMap<Uuid, (Uuid, Uuid)> = HashMap::new();
        let mut mismatches: Vec<Uuid> = Vec::new();
        for (variant_id, patients) in &dataset.variant_map.by_variant {
            // The general annotations of the variant: the union over the patients. A mismatch is
            // a name whose set of values is not the same in every patient that has the name.
            let mut union: BTreeSet<Uuid> = BTreeSet::new();
            let mut reference: HashMap<&str, BTreeSet<&str>> = HashMap::new();
            let mut differs = false;
            for (patient_id, occurrences) in patients {
                let Some(&first) = occurrences.first() else {
                    continue;
                };
                key_of.insert(first, (*patient_id, *variant_id));
                let Some(ids) = ids_of_occurrence.get(&first) else {
                    continue;
                };
                let mut values_of_patient: HashMap<&str, BTreeSet<&str>> = HashMap::new();
                for id in ids {
                    let Some(annotation) = raw.annotations.get(id) else {
                        continue;
                    };
                    if specific.is_specific(&annotation.annotation_name) {
                        specific_of.entry((*patient_id, *variant_id)).or_default().push(*id);
                    } else {
                        union.insert(*id);
                        values_of_patient
                            .entry(annotation.annotation_name.as_str())
                            .or_default()
                            .insert(annotation.annotation_value.as_str());
                    }
                }
                for (name, values) in values_of_patient {
                    match reference.get(name) {
                        Some(known) => differs |= *known != values,
                        None => {
                            reference.insert(name, values);
                        }
                    }
                }
            }
            if differs {
                mismatches.push(*variant_id);
            }
            if !union.is_empty() {
                general_of.insert(*variant_id, union.into_iter().collect());
            }
        }
        mismatches.sort_unstable();
        let mismatch_count = mismatches.len();
        mismatches.truncate(MISMATCH_SAMPLE);
        for ids in specific_of.values_mut() {
            ids.shrink_to_fit();
        }

        let mut type_mismatch_count = 0;
        let mut type_mismatch_names: BTreeSet<&str> = BTreeSet::new();
        for annotation in raw.annotations.values() {
            let (_, fits) = Cell::of_annotation(&annotation.annotation_name, &annotation.annotation_value);
            if !fits {
                type_mismatch_count += 1;
                type_mismatch_names.insert(annotation.annotation_name.as_str());
            }
        }
        let type_mismatch_names: Vec<String> = type_mismatch_names
            .into_iter()
            .take(TYPE_MISMATCH_NAMES)
            .map(str::to_owned)
            .collect();

        let annotation_names: BTreeSet<String> = raw.annotations
            .values()
            .map(|annotation| annotation.annotation_name.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect();

        let mut general_names: BTreeSet<String> = BTreeSet::new();
        let mut specific_names: BTreeSet<String> = BTreeSet::new();
        for name in &annotation_names {
            if specific.is_specific(name) {
                specific_names.insert(name.clone());
            } else {
                general_names.insert(name.clone());
            }
        }

        // One row per SNV class: the smallest variant id among the carried variants of the class.
        let mut row_of_class: HashMap<SnvClass, Uuid> = HashMap::new();
        for variant_id in dataset.variant_map.by_variant.keys() {
            let Some(&class) = class_of.get(variant_id) else {
                continue;
            };
            row_of_class
                .entry(class)
                .and_modify(|current| {
                    if *variant_id < *current {
                        *current = *variant_id;
                    }
                })
                .or_insert(*variant_id);
        }
        let mut rows: Vec<Uuid> = row_of_class.values().copied().collect();
        rows.sort_unstable();
        let mut patients: Vec<Uuid> = by_class.keys().copied().collect();
        patients.sort_unstable();

        let columns = SnvColumns::build(&general_names, &specific_names, &patients);

        Ok(Self {
            simple_variant_of,
            class_of,
            carried,
            by_class,
            general_of,
            specific_of,
            key_of,
            mismatch_count,
            mismatch_sample: mismatches,
            type_mismatch_count,
            type_mismatch_names,
            annotation_names,
            general_names,
            specific_names,
            row_of_class,
            rows,
            patients,
            columns,
        })
    }

    /// The simple variant of `variant_id`.
    pub fn simple_variant_id(&self, variant_id: &Uuid) -> Option<Uuid> {
        self.simple_variant_of.get(variant_id).copied()
    }

    /// The identity class of `variant_id`; `None` for a variant without a simple variant.
    pub fn class_of(&self, variant_id: &Uuid) -> Option<SnvClass> {
        self.class_of.get(variant_id).copied()
    }

    /// The variants `patient_id` carries, each with the patient's first occurrence of it. Only
    /// variants with a simple variant are listed. The order is not defined.
    pub fn carried_by(&self, patient_id: &Uuid) -> &[(Uuid, Uuid)] {
        self.carried.get(patient_id).map_or(&[], Vec::as_slice)
    }

    /// The first occurrence of the SNV `class` in `patient_id`.
    pub fn occurrence_of(&self, patient_id: &Uuid, class: SnvClass) -> Option<Uuid> {
        self.by_class.get(patient_id)?.get(&class).copied()
    }

    /// Every first occurrence of `patient_id`, one per SNV class.
    pub fn occurrences_of_patient<'a>(&'a self, patient_id: &Uuid) -> impl Iterator<Item = Uuid> + 'a {
        self.by_class.get(patient_id).into_iter().flat_map(|classes| classes.values().copied())
    }

    /// The ids of the annotations of an occurrence: the patient-specific ones of its patient,
    /// then the general ones of its variant, each ordered by id. Only the first occurrence of a
    /// variant in a patient has annotations here; any other occurrence has none (until several
    /// callers are told apart, `STORY-004`).
    pub fn annotation_ids(&self, occurrence_id: &Uuid) -> impl Iterator<Item = Uuid> + '_ {
        let key = self.key_of.get(occurrence_id).copied();
        let specific = key.map_or(&[][..], |(patient, variant)| self.specific_ids(&patient, &variant));
        let general = key.map_or(&[][..], |(_, variant)| self.general_ids(&variant));
        specific.iter().chain(general).copied()
    }

    /// The general annotation ids of `variant_id`, ordered by id. The same for every patient.
    pub fn general_ids(&self, variant_id: &Uuid) -> &[Uuid] {
        self.general_of.get(variant_id).map_or(&[], Vec::as_slice)
    }

    /// The patient-specific annotation ids of `patient_id`'s first occurrence of `variant_id`,
    /// ordered by id.
    pub fn specific_ids(&self, patient_id: &Uuid, variant_id: &Uuid) -> &[Uuid] {
        self.specific_of.get(&(*patient_id, *variant_id)).map_or(&[], Vec::as_slice)
    }

    /// The patient and the variant of a first occurrence.
    pub fn patient_and_variant_of(&self, occurrence_id: &Uuid) -> Option<(Uuid, Uuid)> {
        self.key_of.get(occurrence_id).copied()
    }

    /// How many variants have a general annotation whose set of values is not the same in every
    /// patient that has it, and the smallest ids of a few of them.
    pub fn general_mismatches(&self) -> (usize, &[Uuid]) {
        (self.mismatch_count, &self.mismatch_sample)
    }

    /// How many annotation values do not fit the type of their column, and the names of a few of
    /// the annotations they belong to. Such values are delivered unchanged as text.
    pub fn type_mismatches(&self) -> (usize, &[String]) {
        (self.type_mismatch_count, &self.type_mismatch_names)
    }

    /// The distinct annotation names of the dataset.
    pub fn annotation_names(&self) -> &BTreeSet<String> {
        &self.annotation_names
    }

    /// The distinct general annotation names of the dataset.
    pub fn general_names(&self) -> &BTreeSet<String> {
        &self.general_names
    }

    /// The distinct patient-specific annotation names of the dataset.
    pub fn specific_names(&self) -> &BTreeSet<String> {
        &self.specific_names
    }

    /// Every row of the table (one variant per SNV class), ordered by id.
    pub fn rows(&self) -> &[Uuid] {
        &self.rows
    }

    /// The row that shows `variant_id`: the variant that stands for its SNV class. `None` for a
    /// variant that has no simple variant or that no patient carries.
    pub fn row_of(&self, variant_id: &Uuid) -> Option<Uuid> {
        self.row_of_class.get(self.class_of.get(variant_id)?).copied()
    }

    /// The patients that carry at least one variant, ordered by id.
    pub fn patients(&self) -> &[Uuid] {
        &self.patients
    }

    /// The columns of the table: variant fields, general annotations, and the patient-specific
    /// annotations of each patient (`GET /getSnvColumns`).
    pub fn columns(&self) -> &SnvColumns {
        &self.columns
    }

    /// The first occurrence of the row's SNV in `patient_id`, if the patient carries it.
    pub fn row_occurrence(&self, patient_id: &Uuid, row: &Uuid) -> Option<Uuid> {
        self.occurrence_of(patient_id, *self.class_of.get(row)?)
    }

    /// The patient-specific annotation ids of `patient_id` for the row, from the patient's first
    /// occurrence of the row's SNV; empty if the patient does not carry it.
    pub fn row_specific_ids(&self, patient_id: &Uuid, row: &Uuid) -> &[Uuid] {
        let Some((patient, variant)) = self
            .row_occurrence(patient_id, row)
            .and_then(|occurrence| self.key_of.get(&occurrence).copied()) else {
            return &[];
        };
        self.specific_ids(&patient, &variant)
    }
}
