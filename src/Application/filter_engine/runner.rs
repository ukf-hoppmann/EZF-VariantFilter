//! `FilterMain`: orders the filters by complexity, bundles consecutive per-variant filters into
//! one pass, and runs whole-set filters as their own stage.
//!
//! The result equals applying every filter one after the other (all filters are combined with
//! AND). The per-variant pass works on blocks of candidates, one block after the other on a
//! single thread; the result does not depend on the block size.
use super::filter::{
    Candidate,
    Evaluation,
    FilterContext,
    FilterNeeds,
    IFilter,
    SetFilter,
    VariantFilter,
};
use crate::Application::filter_tuning::FilterTuning;

enum Stage<'f> {
    /// Consecutive per-variant filters, in complexity order.
    Bundle(Vec<&'f dyn VariantFilter>),
    Set(&'f dyn SetFilter),
}

pub struct FilterMain {
    filters: Vec<Box<dyn IFilter>>,
    block_size: usize,
}

impl FilterMain {
    /// Sorts `filters` by `complexity()`; equal values keep their order.
    pub fn new(mut filters: Vec<Box<dyn IFilter>>, tuning: &FilterTuning) -> Self {
        filters.sort_by_key(|filter| filter.complexity());
        Self { filters, block_size: tuning.block_size.max(1) }
    }

    pub fn filter_count(&self) -> usize {
        self.filters.len()
    }

    /// The annotation names and patients all filters of the list read.
    pub fn needs(&self) -> FilterNeeds {
        FilterNeeds::of(self.filters.iter().map(|filter| filter.as_ref()))
    }

    /// Runs the candidates through all stages and returns the survivors.
    pub fn run<'a>(
        &self,
        ctx: &FilterContext<'a>,
        candidates: impl Iterator<Item = Candidate<'a>>
    ) -> Vec<Candidate<'a>> {
        let mut stages = self.stages().into_iter();
        let mut current = match stages.next() {
            None => candidates.collect(),
            Some(stage) => self.run_stage(&stage, ctx, candidates),
        };
        for stage in stages {
            current = self.run_stage(&stage, ctx, current.into_iter());
        }
        current
    }

    fn stages(&self) -> Vec<Stage<'_>> {
        let mut stages: Vec<Stage<'_>> = Vec::new();
        for filter in &self.filters {
            match filter.evaluation() {
                Evaluation::PerVariant(variant_filter) =>
                    match stages.last_mut() {
                        Some(Stage::Bundle(bundle)) => bundle.push(variant_filter),
                        _ => stages.push(Stage::Bundle(vec![variant_filter])),
                    }
                Evaluation::WholeSet(set_filter) => stages.push(Stage::Set(set_filter)),
            }
        }
        stages
    }

    fn run_stage<'a>(
        &self,
        stage: &Stage<'_>,
        ctx: &FilterContext<'a>,
        candidates: impl Iterator<Item = Candidate<'a>>
    ) -> Vec<Candidate<'a>> {
        match stage {
            Stage::Bundle(bundle) => self.run_bundle(bundle, ctx, candidates),
            Stage::Set(set_filter) => set_filter.apply(ctx, candidates.collect()),
        }
    }

    /// One pass over the candidates, block by block; each candidate goes through the bundle in
    /// order and stops at the first filter that rejects it.
    fn run_bundle<'a>(
        &self,
        bundle: &[&dyn VariantFilter],
        ctx: &FilterContext<'a>,
        mut candidates: impl Iterator<Item = Candidate<'a>>
    ) -> Vec<Candidate<'a>> {
        let mut survivors = Vec::new();
        loop {
            let block: Vec<Candidate<'a>> = candidates.by_ref().take(self.block_size).collect();
            if block.is_empty() {
                break;
            }
            survivors.extend(
                block
                    .into_iter()
                    .filter(|candidate| bundle.iter().all(|filter| filter.keep(ctx, candidate)))
            );
        }
        survivors
    }
}
