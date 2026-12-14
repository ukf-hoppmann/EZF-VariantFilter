//! The response of a filter request ([`FilterOutcome`]: source, count, generation). It carries no
//! data records; the rows of the table are read through `GET /getSnvTable` (`TASK-053`).
use crate::Application::table_view::TableSource;
use serde::Serialize;

/// The response of `POST /filterSnvData`: the outcome of the filter action, without data records.
/// The rows of the table are read through `GET /getSnvTable`.
#[derive(Debug, Serialize)]
pub struct FilterOutcome {
    /// Where the table reads from now: `filtered` after a filter run, `loaded` after the reset.
    pub source: TableSource,
    pub kept_variant_count: usize,
    /// Load generation of the dataset the outcome refers to.
    pub generation: u64,
}
