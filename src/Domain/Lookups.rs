//! Lookup data derived from a loaded dataset (`TASK-022`, rule R-CACHE-4).
//!
//! [`SnvLookups`] holds what every filter request needs and what does not depend on the filter
//! values: which variant belongs to which simple variant, which variants a patient carries, the
//! identity of an SNV across patients, the annotations of an occurrence, and the distinct
//! annotation names. It is built once, when the dataset is loaded, and kept with the dataset in
//! the cache entry. It holds ids and small numbers only and borrows nothing, so it can live next
//! to the dataset in the same entry. A request reads it and never builds or changes it.
use super::{ Dataset::SnvDataset, Moi::SnvKey };
use std::collections::{ BTreeSet, HashMap };
use uuid::Uuid;

/// The identity of an SNV across patients: chromosome, position, reference, and alternate allele
/// (`Moi::SnvKey`). Variants with the same identity share a class; the class is a small number,
/// so comparing two SNVs does not touch their alleles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SnvClass(u32);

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
    /// `occurrence_id -> annotation ids`, ordered by id. With the occurrence id they form the
    /// key of the annotation map.
    annotations_of: HashMap<Uuid, Vec<Uuid>>,
    /// The distinct annotation names of the dataset.
    annotation_names: BTreeSet<String>,
}

impl SnvLookups {
    /// Builds the lookups of `dataset`: one pass over the simple variants, one over the variant
    /// map, one over the annotation map, and one over the annotations.
    pub fn build(dataset: &SnvDataset) -> Self {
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

        let mut annotations_of: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
        for key in raw.annotation_maps.keys() {
            annotations_of.entry(key.analysis_specific_variant_id).or_default().push(key.annotation_id);
        }
        for ids in annotations_of.values_mut() {
            ids.sort_unstable();
            ids.shrink_to_fit();
        }

        let annotation_names: BTreeSet<String> = raw.annotations
            .values()
            .map(|annotation| annotation.annotation_name.as_str())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(str::to_owned)
            .collect();

        Self { simple_variant_of, class_of, carried, by_class, annotations_of, annotation_names }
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

    /// The ids of the annotations of an occurrence, ordered. Together with the occurrence id
    /// they are the keys of the annotation map.
    pub fn annotation_ids(&self, occurrence_id: &Uuid) -> &[Uuid] {
        self.annotations_of.get(occurrence_id).map_or(&[], Vec::as_slice)
    }

    /// The distinct annotation names of the dataset.
    pub fn annotation_names(&self) -> &BTreeSet<String> {
        &self.annotation_names
    }

    /// An estimate of the memory the lookups use, for the cache's byte budget. It counts the
    /// entries with a factor for the hash tables; it is not exact.
    pub fn estimated_bytes(&self) -> usize {
        const UUID: usize = std::mem::size_of::<Uuid>();
        const TABLE_FACTOR: usize = 2;
        let simple = self.simple_variant_of.len() * 2 * UUID;
        let classes = self.class_of.len() * (UUID + std::mem::size_of::<SnvClass>());
        let carried: usize = self.carried.values().map(|list| list.len() * 2 * UUID).sum();
        let by_class: usize = self.by_class
            .values()
            .map(|map| map.len() * (UUID + std::mem::size_of::<SnvClass>()))
            .sum();
        let annotations: usize = self.annotations_of
            .values()
            .map(|ids| UUID + ids.len() * UUID)
            .sum();
        let names: usize = self.annotation_names.iter().map(String::len).sum();
        (simple + classes + carried + by_class + annotations).saturating_mul(TABLE_FACTOR) + names
    }
}
