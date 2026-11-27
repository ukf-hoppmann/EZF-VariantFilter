//! Builds the table view: the rows (variants) of a source after the table's column filters and sort.
//!
//! All column filters are evaluated in one pass over the ids (early exit, and with only `AND`
//! between the columns the cheapest column first), not one pass per column. The survivors keep
//! the order of the rows they came in. A sort then reads the key of every survivor once, sorts the
//! (key, id) pairs, and drops the keys; the id is the last tie-breaker, so the order is the same
//! on every run and offset pages are stable. Measured on generated trio data this is much faster
//! than reading the key again at every comparison (`tests/README.md`, table view benchmark).
//!
//! The pass may use several threads over contiguous parts of the ids, joined in order, so the
//! result depends neither on the thread count nor on the block size.
use super::{
    columns::{ Key, Reader },
    query::{ Column, ColumnFilter, Join, SortDirection, SortSpec, TableQuery, Test },
};
use crate::{
    Application::filter_tuning::FilterTuning,
    Domain::{ Annotation::AnnotationKind, SnvDataset, SnvLookups },
};
use uuid::Uuid;

/// The rows of the source `loaded`: every variant the loaded patients carry, one per SNV class.
pub fn loaded_rows(lookups: &SnvLookups) -> Vec<Uuid> {
    lookups.rows().to_vec()
}

/// The rows of the source `filtered`: the variants of the surviving occurrences, each row once.
pub fn filtered_rows(lookups: &SnvLookups, occurrence_ids: &[Uuid]) -> Vec<Uuid> {
    let mut rows: Vec<Uuid> = occurrence_ids
        .iter()
        .filter_map(|occurrence| lookups.patient_and_variant_of(occurrence))
        .filter_map(|(_, variant)| lookups.row_of(&variant))
        .collect();
    rows.sort_unstable();
    rows.dedup();
    rows
}

/// Applies `query` (filters and sort, not the rows) to `rows`, the rows of a source of `dataset`.
/// Without a sort in the query the rows are in the default order: chromosome, start position,
/// alternate allele, reference allele, then the variant id (decided 2026-11-26), which also keeps
/// the pages stable.
pub fn build_table_view(
    dataset: &SnvDataset,
    lookups: &SnvLookups,
    rows: &[Uuid],
    query: &TableQuery,
    tuning: &FilterTuning
) -> Vec<Uuid> {
    let reader = Reader::new(&dataset.raw_data, lookups);
    let mut survivors = filter_ids(&reader, rows, query, tuning);
    match &query.sort {
        Some(sort) => sort_ids(&reader, &mut survivors, sort),
        None => default_order(&reader, &mut survivors),
    }
    survivors
}

/// What it costs to read a column and evaluate a test, to order conditions cheapest first.
fn cost(filter: &ColumnFilter) -> (u8, u8) {
    let column = match &filter.column {
        Column::General { kind: AnnotationKind::Integer | AnnotationKind::Boolean, .. } |
        Column::Specific { kind: AnnotationKind::Integer | AnnotationKind::Boolean, .. } => 2,
        Column::General { .. } | Column::Specific { .. } => 3,
        _ => 1,
    };
    let test = match filter.first {
        Test::Blank | Test::NotBlank => 0,
        Test::Number(..) | Test::Bool { .. } => 1,
        Test::Text(..) => 2,
    };
    (column, test)
}

fn filter_ids(
    reader: &Reader<'_>,
    ids: &[Uuid],
    query: &TableQuery,
    tuning: &FilterTuning
) -> Vec<Uuid> {
    if query.filters.is_empty() {
        return ids.to_vec();
    }
    // The order of the conditions only matters for the cost of the pass; with a mix of AND and
    // OR it also matters for the result, so it stays as the UI sent it.
    let mut filters: Vec<&ColumnFilter> = query.filters.iter().collect();
    if query.joins.iter().all(|join| *join == Join::And) {
        filters.sort_by_key(|filter| cost(filter));
    }
    let filters = &filters;
    let joins = &query.joins;
    let keep = move |id: &Uuid| passes(reader, filters, joins, id);

    let threads = tuning.threads.max(1);
    if threads == 1 || ids.len() <= tuning.block_size.max(1) {
        return ids.iter().filter(|id| keep(id)).copied().collect();
    }
    let part = ids.len().div_ceil(threads);
    std::thread::scope(|scope| {
        let handles: Vec<_> = ids
            .chunks(part)
            .map(|chunk| scope.spawn(move || chunk.iter().filter(|id| keep(id)).copied().collect::<Vec<Uuid>>()))
            .collect();
        let mut survivors = Vec::new();
        for handle in handles {
            // A panic of a worker is a bug, not a client error; it is passed on to the caller.
            match handle.join() {
                Ok(part) => survivors.extend(part),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        survivors
    })
}

/// The column filters of one occurrence, left to right with early exit.
fn passes(reader: &Reader<'_>, filters: &[&ColumnFilter], joins: &[Join], id: &Uuid) -> bool {
    let Some((first, rest)) = filters.split_first() else {
        return true;
    };
    let mut result = reader.matches(first, id);
    for (filter, join) in rest.iter().zip(joins) {
        result = match join {
            Join::And => result && reader.matches(filter, id),
            Join::Or => result || reader.matches(filter, id),
        };
    }
    result
}

/// Sorts `ids` by the key of the sort column. Equal keys are ordered by the occurrence id; when
/// the table is sorted by chromosome they are ordered by start position first, so a chromosome
/// column shows its positions in order (the default order of a filtered result).
fn sort_ids(reader: &Reader<'_>, ids: &mut Vec<Uuid>, sort: &SortSpec) {
    let secondary = matches!(sort.column, Column::Chromosome).then_some(Column::StartPosition);
    let mut triples: Vec<_> = ids
        .iter()
        .map(|id| {
            let second = secondary.as_ref().map_or(Key::Missing, |column| reader.key(column, id));
            (reader.key(&sort.column, id), second, *id)
        })
        .collect();
    triples.sort_unstable_by(|a, b| {
        a.0
            .compare(&b.0, sort.direction)
            .then_with(|| a.1.compare(&b.1, SortDirection::Asc))
            .then_with(|| a.2.cmp(&b.2))
    });
    ids.clear();
    ids.extend(triples.into_iter().map(|(_, _, id)| id));
}

/// The default order of the rows: chromosome, start position, alternate allele, reference allele,
/// then the id.
fn default_order(reader: &Reader<'_>, ids: &mut Vec<Uuid>) {
    let mut rows: Vec<_> = ids
        .iter()
        .map(|id| {
            (
                reader.key(&Column::Chromosome, id),
                reader.key(&Column::StartPosition, id),
                reader.key(&Column::AltAllele, id),
                reader.key(&Column::ReferenceAllele, id),
                *id,
            )
        })
        .collect();
    rows.sort_unstable_by(|a, b| {
        a.0
            .compare(&b.0, SortDirection::Asc)
            .then_with(|| a.1.compare(&b.1, SortDirection::Asc))
            .then_with(|| a.2.compare(&b.2, SortDirection::Asc))
            .then_with(|| a.3.compare(&b.3, SortDirection::Asc))
            .then_with(|| a.4.cmp(&b.4))
    });
    ids.clear();
    ids.extend(rows.into_iter().map(|row| row.4));
}
