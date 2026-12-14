//! The table view (`TASK-010`, `TASK-042`): the ordered rows that a UI table shows. A row is a
//! variant (one per SNV class). The source of the rows follows the session state: `loaded` (no
//! filter settings) shows every loaded variant, `filtered` the variants of the filtered result.
//!
//! Layers: the SNV cache holds the data, our filter leaves the ordered ids of the surviving
//! occurrences (filtered-result cache), and the table filter and sort reduce and order the rows
//! of the source once more (the table view). A page is a slice of the table view; its records are read from
//! the SNV cache's dataset (R-CACHE-1). The table query keeps the form `EZF-Backend` and `ezf-ui`
//! use, so the AG Grid table stays reusable.
//!
//! - [`query`]: the table query of the UI as a typed query, with its checks.
//! - [`columns`]: the value, the filter test, and the sort key of a column for an occurrence.
//! - [`build`]: one pass over the ids with all column filters, then one sort.
//! - [`page`]: a slice of the table view, written as rows from the dataset.
mod build;
mod columns;
mod page;
mod query;

pub use build::{ build_table_view, filtered_rows, loaded_rows };
pub use columns::{ Key, Reader, Value, Values };
pub use page::{ TablePageResponse, TableRow, VariantPart };
pub use query::{
    Column,
    ColumnFilter,
    DEFAULT_PAGE_ROWS,
    Join,
    MAX_PAGE_ROWS,
    NumberCmp,
    RowRange,
    SortDirection,
    SortSpec,
    TableQuery,
    Test,
    TextCmp,
    parse_table_query,
};

/// Where the rows of the table come from, decided by the session state, never by the request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TableSource {
    /// The session holds no filter settings: every loaded variant.
    Loaded,
    /// The session holds filter settings: the variants of the filtered result.
    Filtered,
}
