/// Wire-format contract for the SNV filter request (`TASK-008`).
///
/// This module defines the typed `FilterSettings` POST payload described in
/// `docs/development/interfaces/filter-contract.md`. It is the transport/REST-facing DTO layer only:
/// structural (de)serialization, `JsonSchema` for Swagger, and simple derive-based equality.
/// Business validation (operator arity, datatype matching, parent-role constraints, ...) is
/// implemented in `Plugins/VariantFilter/src/Application/filter_settings.rs`, which is allowed
/// to depend on these DTOs. Like the other `Domain` modules they are plain data types; the
/// impact classification used in `impact_set` is `Annotation::ImpactSeverity`.
///
/// # Structures
///
/// - [`FilterSettings`]: the full POST payload (one canonical index patient, simple/complex/
///   custom filters).
/// - [`SimpleFilterParameter`]: explicit UI filters (panel/lookup genes, read depth, gnomAD
///   frequency, impact) that apply only to index variants.
/// - [`ComplexFilterParameter`]: the inheritance-mode (MOI) filter; parent UUIDs are optional
///   and select Index-only/Duo/Trio.
/// - [`CustomFilter`]: a generic column comparison (column, data type, operator, typed values).
///
/// # Enums
///
/// - [`ModeOfInheritance`]: `DOM` | `REC` | `COMP_HET`.
/// - [`ImpactSeverity`]: `HIGH` | `MED` | `LOW` | `MODIFIER`.
/// - [`CustomFilterDataType`]: the typed value kinds a `CustomFilter` may compare.
/// - [`CustomFilterOperator`]: the first supported operator set.
/// - [`CustomFilterValue`]: one typed comparison value.
use super::Annotation::ImpactSeverity;
use chrono::NaiveDateTime;
use schemars::JsonSchema;
use serde::{ Deserialize, Serialize };
use uuid::Uuid;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModeOfInheritance {
    #[default]
    Dom,
    Rec,
    CompHet,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomFilterDataType {
    #[default]
    Integer,
    Float,
    String,
    Boolean,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CustomFilterOperator {
    #[default]
    Equals,
    In,
    GreaterThan,
    GreaterOrEqual,
    LessThan,
    LessOrEqual,
    Between,
}

/// One typed comparison value for a [`CustomFilter`]. Every value carried in
/// `CustomFilter::values` must match the filter's declared `data_type`; that cross-check is
/// business validation, not something `serde`/`schemars` can express structurally.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(untagged)]
pub enum CustomFilterValue {
    Integer(i64),
    Float(f64),
    String(String),
    Boolean(bool),
}

/// Explicit UI filters. Each `is_*_filter` flag gates the corresponding value(s); a filter with
/// its flag set to `false` is inactive regardless of the value fields. Panel/lookup gene lists
/// are compared against `hugo_symbol` (see the contract's "Derived simple-filter values"
/// section) as a set intersection, not `CustomFilter` instances.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct SimpleFilterParameter {
    pub is_cnv_change_filter: bool,
    pub min_cnv_gain: Option<i64>,
    pub min_cnv_loss: Option<i64>,

    pub is_panel_filter: bool,
    pub panel_gene_set: Vec<String>,

    pub is_lookup_filter: bool,
    pub lookup_gene_set: Vec<String>,

    pub is_read_depth_filter: bool,
    pub min_read_depth: Option<i64>,

    pub is_gnomad_filter: bool,
    /// Fractional frequency in the inclusive range `0.0..=1.0`.
    pub max_frequency: Option<f64>,

    pub is_impact_filter: bool,
    pub impact_set: Vec<ImpactSeverity>,
}

/// The inheritance-mode (MOI) filter. `paternal_uuid`/`maternal_uuid` are optional: no parent
/// selects Index-only, one parent selects Duo, both select Trio. `stringent` gates the
/// gene-MOI check (`docs/development/interfaces/filter-contract.md`, "Gene-MOI and Stringent") and is a
/// complex-filter option, not a simple filter.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ComplexFilterParameter {
    #[schemars(with = "Option<String>")]
    pub paternal_uuid: Option<Uuid>,
    #[schemars(with = "Option<String>")]
    pub maternal_uuid: Option<Uuid>,
    pub mode_of_inheritance: ModeOfInheritance,
    pub check_for_denovo: bool,
    pub paternal_disease_known: bool,
    pub maternal_disease_known: bool,
    pub stringent: bool,
    /// Reserved for a later CNV extension; has no evaluation path until CNV data exists.
    pub include_cnvs: bool,
}

/// A generic column comparison. The UI may only select `filter_column` from the known-column
/// list supplied by the backend; the backend still validates that the selected column exists.
/// String comparisons are case-insensitive in the first release.
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CustomFilter {
    pub filter_column: String,
    pub data_type: CustomFilterDataType,
    pub operator: CustomFilterOperator,
    pub values: Vec<CustomFilterValue>,
}

/// The full typed POST payload. Exactly one canonical index patient. Simple filters apply only
/// to index variants. All active filters (simple, custom, complex) are combined with AND in
/// this first release; the contract must permit a later OR extension without breaking this
/// shape (see `docs/development/interfaces/filter-contract.md`, "Evaluation order").
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FilterSettings {
    #[schemars(with = "String")]
    pub index_uuid: Uuid,
    pub simple_filter_parameter: SimpleFilterParameter,
    pub complex_filter_parameter: ComplexFilterParameter,
    pub custom_filters: Vec<CustomFilter>,
}

/// The filter a session has applied: its settings, how many variants it kept, and when. It is kept
/// by the session (the `state` sub-cache) and holds no data records (R-CACHE-6).
#[derive(Debug, Clone, PartialEq)]
pub struct AppliedFilter {
    pub settings: FilterSettings,
    pub kept_variant_count: usize,
    pub applied_at: NaiveDateTime,
}

/// The table query of a table page request (`TASK-010`): the filter and sort of the UI table and
/// the rows it asks for. The form is the one `EZF-Backend` and `ezf-ui` already use, so the AG
/// Grid table is reusable; the table query is sent base64-encoded as the `filter` query parameter.
/// Every field the UI may leave out or set to `null` is optional, and fields that only describe
/// the JSON schema (`type`, `description`, `required`) are accepted and ignored. Parsing the
/// column names and expressions is `Application::table_view`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableFilterRoot {
    pub tablefilterquery: TableFilterQuery,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableFilterQuery {
    pub properties: TableProperties,
}

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableProperties {
    #[serde(default)]
    pub sorting: Option<TableSorting>,
    #[serde(default)]
    pub filtering: Option<TableFiltering>,
    #[serde(default)]
    pub startrow: Option<TableStartRow>,
    #[serde(default)]
    pub endrow: Option<TableEndRow>,
}

/// One sort column; `order` is `asc` or `desc`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSorting {
    /// The path of the column in the row, as `path` of `GET /getSnvColumns` (for example
    /// `["specific", "<patient_id>", "zygosity"]`).
    pub column: Vec<String>,
    pub order: String,
}

/// The column filters and the conjunctions between them (`AND` or `OR`, one fewer than columns;
/// a missing one means `AND`).
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableFiltering {
    #[serde(default)]
    pub conjunctions: Vec<String>,
    #[serde(default)]
    pub columns: Vec<TableFilterColumn>,
}

/// One column filter: the column is named by `pivot`, its path in the row (as `path` of
/// `GET /getSnvColumns`); `type` and `table` only matter for the
/// process tables of `EZF-Backend` and are ignored here. `expression` is the filter text, for
/// example `contains+abc` or `greaterThanOrEqual+5+AND+lessThanOrEqual+9`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableFilterColumn {
    pub pivot: Vec<String>,
    pub expression: String,
}

/// The first row asked for: `0`, or the 1-based number of the first row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableStartRow {
    pub minimum: i64,
}

/// The end row asked for (exclusive in zero-based counting).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableEndRow {
    pub maximum: i64,
}
