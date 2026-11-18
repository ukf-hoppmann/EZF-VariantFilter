//! `FilterMain`: orders the filters by complexity, bundles consecutive per-variant filters into
//! one pass, and runs whole-set filters as their own stage.
//!
//! The result equals applying every filter one after the other (all filters are combined with
//! AND). The per-variant pass works on blocks of candidates. With one thread (the default) the
//! blocks are worked through one after the other on the calling thread; with more threads
//! (`FilterTuning::threads`) the threads take the blocks in turn and the survivors are joined in
//! block order. The result, including its order, depends neither on the block size nor on the
//! thread count. Whole-set filters always run on the calling thread, after the pass has been
//! joined.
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
use std::{ sync::atomic::{ AtomicUsize, Ordering }, thread };

enum Stage<'f> {
    /// Consecutive per-variant filters, in complexity order.
    Bundle(Vec<&'f dyn VariantFilter>),
    Set(&'f dyn SetFilter),
}

pub struct FilterMain {
    filters: Vec<Box<dyn IFilter>>,
    block_size: usize,
    threads: usize,
}

impl FilterMain {
    /// Sorts `filters` by `complexity()`; equal values keep their order.
    pub fn new(mut filters: Vec<Box<dyn IFilter>>, tuning: &FilterTuning) -> Self {
        filters.sort_by_key(|filter| filter.complexity());
        Self { filters, block_size: tuning.block_size.max(1), threads: tuning.threads.max(1) }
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
        if self.threads > 1 {
            return self.run_bundle_parallel(bundle, ctx, candidates.collect());
        }
        let mut survivors = Vec::new();
        loop {
            let block: Vec<Candidate<'a>> = candidates.by_ref().take(self.block_size).collect();
            if block.is_empty() {
                break;
            }
            survivors.extend(filter_block(bundle, ctx, &block));
        }
        survivors
    }

    /// The same pass on several threads. The candidates are cut into blocks; the calling thread
    /// and up to `threads - 1` helpers take the next free block until none is left. The survivors
    /// of the blocks are joined in block order, so the result equals the single-thread run.
    /// Helpers are scoped threads of this call: no pool and no state that outlives the request.
    fn run_bundle_parallel<'a>(
        &self,
        bundle: &[&dyn VariantFilter],
        ctx: &FilterContext<'a>,
        candidates: Vec<Candidate<'a>>
    ) -> Vec<Candidate<'a>> {
        let blocks: Vec<&[Candidate<'a>]> = candidates.chunks(self.block_size).collect();
        let next_block = AtomicUsize::new(0);
        let work = || {
            let mut done: Vec<(usize, Vec<Candidate<'a>>)> = Vec::new();
            loop {
                let index = next_block.fetch_add(1, Ordering::Relaxed);
                let Some(block) = blocks.get(index) else {
                    break;
                };
                done.push((index, filter_block(bundle, ctx, block)));
            }
            done
        };

        let helpers = self.threads.min(blocks.len()).saturating_sub(1);
        let mut finished = thread::scope(|scope| {
            // A helper that cannot be started is skipped: the other threads take its blocks.
            let handles: Vec<_> = (0..helpers)
                .filter_map(|_| thread::Builder::new().spawn_scoped(scope, &work).ok())
                .collect();
            let mut finished = work();
            for handle in handles {
                match handle.join() {
                    Ok(done) => finished.extend(done),
                    // A panic of a filter is not swallowed: it continues on the calling thread.
                    Err(payload) => std::panic::resume_unwind(payload),
                }
            }
            finished
        });
        finished.sort_by_key(|(index, _)| *index);
        finished
            .into_iter()
            .flat_map(|(_, survivors)| survivors)
            .collect()
    }
}

/// The candidates of `block` that every filter of the bundle keeps, in order.
fn filter_block<'a>(
    bundle: &[&dyn VariantFilter],
    ctx: &FilterContext<'a>,
    block: &[Candidate<'a>]
) -> Vec<Candidate<'a>> {
    block
        .iter()
        .filter(|candidate| bundle.iter().all(|filter| filter.keep(ctx, candidate)))
        .copied()
        .collect()
}
