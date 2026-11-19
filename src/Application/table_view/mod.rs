//! The table view (`TASK-010`): the ordered ids that a UI table shows, built from a filtered result
//! and the table's own filter and sort.
//!
//! Layers: the SNV cache holds the data, our filter leaves the ordered ids of the surviving
//! occurrences (filtered-result cache), and the table filter and sort reduce and order these ids
//! once more (the table view). A page is a slice of the table view; its records are read from
//! the SNV cache's dataset (R-CACHE-1). The table query keeps the form `EZF-Backend` and `ezf-ui`
//! use, so the AG Grid table stays reusable.
//!
//! - [`query`]: the table query of the UI as a typed query, with its checks.
//! - [`columns`]: the value, the filter test, and the sort key of a column for an occurrence.
//! - [`build`]: one pass over the ids with all column filters, then one sort.
//! - [`page`]: a slice of the table view, written from the dataset.
mod build;
mod columns;
mod page;
mod query;

pub use build::build_table_view;
pub use columns::{ Key, Reader, Value };
pub use page::TablePageResponse;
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
