//! A page of the table view: a slice of the ordered ids, written from the cached dataset.
//!
//! The records come from the SNV cache's dataset by the ids of the slice (R-CACHE-1), through the
//! same [`SurvivorsView`] that writes the complete filter response, so the records of a page have
//! the shape of the unfiltered data for those occurrences. The tables of that shape are keyed by
//! id and carry no row order, so the response also lists the ids of the page in table order.
use super::{ TableSource, query::RowRange };
use crate::{
    Application::filter_engine::SurvivorsView,
    Domain::{ SnvDataset, SnvLookups, VariantFilterError },
};
use serde::Serialize;
use uuid::Uuid;

/// The response of one page request.
#[derive(Debug, Serialize)]
pub struct TablePageResponse<'a> {
    /// Where the rows come from: `loaded` or `filtered`.
    pub source: TableSource,
    /// The number of rows of the table view (after the table filter), not of the page.
    pub total: usize,
    /// The zero-based index in the table view of the first row of the page.
    pub offset: usize,
    /// The variant ids (rows) of the page in table order; the first row of the page is the first id.
    pub variant_ids: &'a [Uuid],
    /// The records of the page: the first occurrence of each row's SNV in every patient that
    /// carries it, in the shape of the filter response.
    pub raw_data: SurvivorsView<'a>,
}

impl<'a> TablePageResponse<'a> {
    /// The page `range` of `view_ids`. A range that reaches past the end is shortened; one that
    /// starts past the end gives an empty page, which still reports the total.
    pub fn new(
        dataset: &'a SnvDataset,
        lookups: &SnvLookups,
        source: TableSource,
        view_ids: &'a [Uuid],
        range: RowRange
    ) -> Result<Self, VariantFilterError> {
        let total = view_ids.len();
        let start = range.start.min(total);
        let end = range.end.min(total).max(start);
        let page = &view_ids[start..end];
        let occurrences: Vec<Uuid> = page
            .iter()
            .flat_map(|row| {
                lookups.patients().iter().filter_map(move |patient| lookups.row_occurrence(patient, row))
            })
            .collect();
        Ok(Self {
            source,
            total,
            offset: start,
            variant_ids: page,
            raw_data: SurvivorsView::new(dataset, lookups, &occurrences)?,
        })
    }
}
