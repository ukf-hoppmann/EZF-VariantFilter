//! The variants of the parents a filter compares the index with.
//!
//! Only the declared parents are indexed (not every patient of the dataset), and the keys borrow
//! their alleles from the dataset. An SNV is identified by chromosome, position, reference, and
//! alternate allele, not by the variant id (`Domain::Moi::SnvKey`).
use crate::Domain::{ Dataset::SnvDataset, Moi::SnvKey, RawData::SimpleVariantRecord };
use std::collections::HashMap;
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct ParentIndex<'a> {
    by_parent: HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>>,
}

impl<'a> ParentIndex<'a> {
    /// Indexes the variants of `parents`: for every variant the first occurrence of the parent.
    pub fn build(dataset: &'a SnvDataset, parents: impl IntoIterator<Item = Uuid>) -> Self {
        let simple_variants = simple_variants_by_variant_id(dataset);
        Self::build_with(dataset, &simple_variants, parents)
    }

    pub(super) fn build_with(
        dataset: &'a SnvDataset,
        simple_variants: &HashMap<Uuid, &'a SimpleVariantRecord>,
        parents: impl IntoIterator<Item = Uuid>
    ) -> Self {
        let mut by_parent: HashMap<Uuid, HashMap<SnvKey<'a>, Uuid>> = parents
            .into_iter()
            .map(|parent_id| (parent_id, HashMap::new()))
            .collect();
        if by_parent.is_empty() {
            return Self { by_parent };
        }
        for (variant_id, patients) in &dataset.variant_map.by_variant {
            let Some(&simple_variant) = simple_variants.get(variant_id) else {
                continue;
            };
            let key = SnvKey::from_variant(simple_variant);
            for (parent_id, index) in &mut by_parent {
                if let Some(&occurrence_id) = patients.get(parent_id).and_then(|list| list.first()) {
                    index.insert(key, occurrence_id);
                }
            }
        }
        Self { by_parent }
    }

    /// The occurrence of `parent_id` that carries `key`, if any. `None` also for a parent that
    /// was not declared.
    pub fn occurrence(&self, parent_id: &Uuid, key: &SnvKey<'_>) -> Option<Uuid> {
        self.by_parent.get(parent_id)?.get(key).copied()
    }

    /// Every indexed occurrence of every declared parent.
    pub fn occurrences(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.by_parent.values().flat_map(|index| index.values().copied())
    }
}

pub(super) fn simple_variants_by_variant_id(
    dataset: &SnvDataset
) -> HashMap<Uuid, &SimpleVariantRecord> {
    dataset.raw_data.simple_variants
        .values()
        .map(|simple_variant| (simple_variant.variant_id, simple_variant))
        .collect()
}
