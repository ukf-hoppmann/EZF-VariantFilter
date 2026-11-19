//! The variants of the parents a filter compares the index with.
//!
//! Only the declared parents are visible, and an SNV is identified by its class (chromosome,
//! position, reference, and alternate allele, not by the variant id; `Domain::SnvLookups`). The
//! data comes from the lookups that were built when the dataset was loaded (R-CACHE-4); building
//! the index of a run copies nothing.
use crate::Domain::{ SnvClass, SnvLookups };
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Debug)]
pub struct ParentIndex<'a> {
    lookups: &'a SnvLookups,
    declared: BTreeSet<Uuid>,
}

impl<'a> ParentIndex<'a> {
    /// The index over the variants of `parents`: for every SNV the first occurrence of the parent.
    pub fn new(lookups: &'a SnvLookups, parents: impl IntoIterator<Item = Uuid>) -> Self {
        Self { lookups, declared: parents.into_iter().collect() }
    }

    /// The occurrence of `parent_id` that carries the SNV `class`, if any. `None` also for a
    /// parent that was not declared.
    pub fn occurrence(&self, parent_id: &Uuid, class: SnvClass) -> Option<Uuid> {
        if !self.declared.contains(parent_id) {
            return None;
        }
        self.lookups.occurrence_of(parent_id, class)
    }

    /// Every indexed occurrence of every declared parent.
    pub fn occurrences(&self) -> impl Iterator<Item = Uuid> + '_ {
        self.declared.iter().flat_map(|parent_id| self.lookups.occurrences_of_patient(parent_id))
    }
}
