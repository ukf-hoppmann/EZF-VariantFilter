//! Shared test helpers: a dataset with numbered variants and counting dummy filters.
use crate::common::FixtureBuilder;
use std::sync::{ Arc, Mutex, atomic::{ AtomicUsize, Ordering } };
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::{
        Candidate,
        Evaluation,
        FilterContext,
        IFilter,
        SetFilter,
        VariantFilter as VariantFilterTrait,
    },
    Domain::{ Chromosome, SnvDataset },
};

/// One index patient with `count` variants at the positions `1..=count`.
pub fn dataset_with_positions(count: i64) -> (SnvDataset, Uuid) {
    let mut builder = FixtureBuilder::default();
    let (index_id, analysis_id) = builder.add_patient_with_analysis();
    for position in 1..=count {
        let variant_id = builder.add_variant(Chromosome::One, position, "A", "G");
        builder.add_occurrence(variant_id, analysis_id, "het", &[]);
    }
    (builder.build(), index_id)
}

pub fn position(candidate: &Candidate<'_>) -> i64 {
    candidate.variant.start_position
}

/// Accepts a candidate when `accept(position)` is true; records every call.
pub struct RecordingFilter {
    pub name: &'static str,
    pub complexity: u32,
    pub accept: fn(i64) -> bool,
    pub calls: Arc<AtomicUsize>,
    pub log: Arc<Mutex<Vec<&'static str>>>,
}

impl RecordingFilter {
    pub fn new(name: &'static str, complexity: u32, accept: fn(i64) -> bool) -> Self {
        Self {
            name,
            complexity,
            accept,
            calls: Arc::new(AtomicUsize::new(0)),
            log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    pub fn with_log(mut self, log: &Arc<Mutex<Vec<&'static str>>>) -> Self {
        self.log = Arc::clone(log);
        self
    }

}

impl VariantFilterTrait for RecordingFilter {
    fn keep(&self, _ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.log.lock().unwrap().push(self.name);
        (self.accept)(position(candidate))
    }
}

impl IFilter for RecordingFilter {
    fn complexity(&self) -> u32 {
        self.complexity
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }

    fn required_annotations(&self) -> Vec<&str> {
        Vec::new()
    }
}

/// A whole-set filter that keeps the `limit` candidates with the lowest positions and records
/// how many candidates it received.
pub struct LowestPositionsFilter {
    pub complexity: u32,
    pub limit: usize,
    pub seen: Arc<AtomicUsize>,
}

impl SetFilter for LowestPositionsFilter {
    fn apply<'a>(&self, _ctx: &FilterContext<'a>, mut set: Vec<Candidate<'a>>) -> Vec<Candidate<'a>> {
        self.seen.store(set.len(), Ordering::SeqCst);
        set.sort_by_key(|candidate| position(candidate));
        set.truncate(self.limit);
        set
    }
}

impl IFilter for LowestPositionsFilter {
    fn complexity(&self) -> u32 {
        self.complexity
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::WholeSet(self)
    }

    fn required_annotations(&self) -> Vec<&str> {
        Vec::new()
    }
}
