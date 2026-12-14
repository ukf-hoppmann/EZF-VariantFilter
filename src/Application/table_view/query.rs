//! The table query as a typed query.
//!
//! [`parse_table_query`] turns the JSON the UI sends (`Domain::SnvFilter::TableFilterRoot`) into
//! a [`TableQuery`]: it resolves the column names against the loaded dataset, compiles every
//! filter expression into typed [`Test`]s that fit their column, and converts the rows the grid
//! asks for into a zero-based, half-open [`RowRange`]. Everything that cannot be used is reported
//! as `InvalidTableQuery` before any id is looked at.
//!
//! The expression syntax is the one `ezf-ui` writes: `operator`, `operator+value`, or several of
//! them joined by `+AND+` or `+OR+`, for example `greaterThanOrEqual+5+AND+lessThanOrEqual+9`.
//! A `+` inside a value is kept: a value ends only at an `AND` or `OR` that is followed by an
//! operator.
use crate::Domain::{
    Annotation::{ AnnotationKind, annotation_kind },
    SnvFilter::{
        TableEndRow,
        TableFilterColumn,
        TableFilterRoot,
        TableSorting,
        TableStartRow,
    },
    SnvLookups,
    VariantFilterError,
};
use serde::Serialize;
use uuid::Uuid;

/// Rows of a page when the query names no end row (the block size of the UI grid).
pub const DEFAULT_PAGE_ROWS: usize = 100;

/// The most rows one page holds; a larger request is shortened to this.
pub const MAX_PAGE_ROWS: usize = 1000;

/// A column of the table (a row is a variant). A column is named by its path in the row, as
/// `path` of the column definition: `["variant", <field>]` for the built-in fields of the variant,
/// `["general", <name>]` for a general annotation (one value set per variant), and
/// `["specific", <patient uuid>, <name>]` for a patient-specific annotation of that patient. The
/// name of an annotation is the `annotation_name` of the database; the display name is the UI's
/// concern.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum Column {
    Chromosome,
    StartPosition,
    EndPosition,
    ReferenceAllele,
    AltAllele,
    VariantType,
    General {
        name: String,
        kind: AnnotationKind,
    },
    Specific {
        patient: Uuid,
        name: String,
        kind: AnnotationKind,
    },
}

impl Column {
    /// The annotation kind of an annotation column; `None` for a built-in column.
    pub fn annotation_kind(&self) -> Option<AnnotationKind> {
        match self {
            Column::General { kind, .. } | Column::Specific { kind, .. } => Some(*kind),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum NumberCmp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TextCmp {
    Contains,
    NotContains,
    Equals,
    NotEqual,
    StartsWith,
    EndsWith,
}

/// One condition on the value of a column, typed for that column.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Test {
    /// No value, or only white space.
    Blank,
    NotBlank,
    Number(NumberCmp, f64),
    Text(TextCmp, String),
    /// `equals` (`negate` false) or `notEqual` (`negate` true) on a boolean column.
    Bool {
        expected: bool,
        negate: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Join {
    And,
    Or,
}

/// The conditions on one column; they are evaluated from left to right.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ColumnFilter {
    pub column: Column,
    pub first: Test,
    pub rest: Vec<(Join, Test)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SortSpec {
    pub column: Column,
    pub direction: SortDirection,
}

/// The rows of a page: `start` is zero-based, `end` exclusive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RowRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TableQuery {
    pub sort: Option<SortSpec>,
    pub filters: Vec<ColumnFilter>,
    /// Between neighbouring column filters: `joins[i]` joins `filters[i]` and `filters[i + 1]`.
    pub joins: Vec<Join>,
    pub range: RowRange,
}

impl TableQuery {
    /// Names filter and sort, not the rows: the same fingerprint means the same table view.
    pub fn fingerprint(&self) -> String {
        serde_json::to_string(&(&self.sort, &self.filters, &self.joins)).unwrap_or_default()
    }
}

fn invalid(detail: impl Into<String>) -> VariantFilterError {
    VariantFilterError::InvalidTableQuery { detail: detail.into() }
}

/// Resolves and checks `root` against the loaded dataset.
pub fn parse_table_query(
    root: &TableFilterRoot,
    lookups: &SnvLookups
) -> Result<TableQuery, VariantFilterError> {
    let properties = &root.tablefilterquery.properties;
    let sort = properties.sorting.as_ref().map(|sorting| parse_sort(sorting, lookups)).transpose()?;

    let mut filters = Vec::new();
    let mut joins = Vec::new();
    if let Some(filtering) = &properties.filtering {
        for column_filter in &filtering.columns {
            filters.push(parse_column_filter(column_filter, lookups)?);
        }
        for index in 0..filters.len().saturating_sub(1) {
            joins.push(match filtering.conjunctions.get(index) {
                None => Join::And,
                Some(text) => parse_join(text).ok_or_else(||
                    invalid(format!("the conjunction `{text}` is neither AND nor OR"))
                )?,
            });
        }
    }

    let range = parse_range(properties.startrow.as_ref(), properties.endrow.as_ref())?;
    Ok(TableQuery { sort, filters, joins, range })
}

fn resolve_column(path: &[String], lookups: &SnvLookups) -> Result<Column, VariantFilterError> {
    // The path may name a patient or a name; only its shape is reported, never the members.
    let unknown = || invalid("the column path does not name a column of the loaded data");
    let members: Vec<&str> = path.iter().map(String::as_str).collect();
    Ok(match members.as_slice() {
        ["variant", field] =>
            match *field {
                "chromosome" => Column::Chromosome,
                "start_position" => Column::StartPosition,
                "end_position" => Column::EndPosition,
                "reference_allele" => Column::ReferenceAllele,
                "alt_allele" => Column::AltAllele,
                "variant_type" => Column::VariantType,
                _ => {
                    return Err(unknown());
                }
            }
        ["general", name] if lookups.general_names().contains(*name) =>
            Column::General { name: (*name).to_owned(), kind: annotation_kind(name) },
        ["specific", patient, name] => {
            let patient = Uuid::parse_str(patient).map_err(|_| unknown())?;
            if !lookups.patients().contains(&patient) || !lookups.specific_names().contains(*name) {
                return Err(unknown());
            }
            Column::Specific { patient, name: (*name).to_owned(), kind: annotation_kind(name) }
        }
        _ => {
            return Err(unknown());
        }
    })
}

fn parse_sort(sorting: &TableSorting, lookups: &SnvLookups) -> Result<SortSpec, VariantFilterError> {
    let direction = match sorting.order.to_ascii_lowercase().as_str() {
        "asc" => SortDirection::Asc,
        "desc" => SortDirection::Desc,
        other => {
            return Err(invalid(format!("the sort order `{other}` is neither asc nor desc")));
        }
    };
    Ok(SortSpec { column: resolve_column(&sorting.column, lookups)?, direction })
}

fn parse_join(text: &str) -> Option<Join> {
    match text.to_ascii_uppercase().as_str() {
        "AND" => Some(Join::And),
        "OR" => Some(Join::Or),
        _ => None,
    }
}

fn parse_range(
    start_row: Option<&TableStartRow>,
    end_row: Option<&TableEndRow>
) -> Result<RowRange, VariantFilterError> {
    // The UI sends 0 for the first row and `start + 1` for every later block.
    let start = match start_row {
        None => 0,
        Some(row) if row.minimum < 0 => {
            return Err(invalid("the start row is negative"));
        }
        Some(row) => (row.minimum as usize).saturating_sub(1),
    };
    let end = match end_row {
        None => start.saturating_add(DEFAULT_PAGE_ROWS),
        Some(row) if row.maximum < 0 => {
            return Err(invalid("the end row is negative"));
        }
        Some(row) => row.maximum as usize,
    };
    if end <= start {
        return Err(invalid("the rows asked for are an empty range"));
    }
    Ok(RowRange { start, end: end.min(start.saturating_add(MAX_PAGE_ROWS)) })
}

/// How a column compares: as text, as a number, as a boolean, or as stored text that may hold
/// numbers (annotations without a known type).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Text,
    Number,
    Bool,
    Mixed,
}

fn class_of(column: &Column) -> Class {
    match column {
        Column::Chromosome | Column::ReferenceAllele | Column::AltAllele | Column::VariantType =>
            Class::Text,
        Column::StartPosition | Column::EndPosition => Class::Number,
        Column::General { kind, .. } | Column::Specific { kind, .. } =>
            match kind {
                AnnotationKind::Integer => Class::Number,
                AnnotationKind::Boolean => Class::Bool,
                AnnotationKind::Zygosity => Class::Text,
                AnnotationKind::String => Class::Mixed,
            }
    }
}

fn parse_column_filter(
    filter: &TableFilterColumn,
    lookups: &SnvLookups
) -> Result<ColumnFilter, VariantFilterError> {
    let column = resolve_column(&filter.pivot, lookups)?;
    let (first, rest) = parse_expression(&filter.expression, &column)?;
    Ok(ColumnFilter { column, first, rest })
}

const OPERATORS: [&str; 12] = [
    "contains",
    "notContains",
    "equals",
    "notEqual",
    "startsWith",
    "endsWith",
    "lessThan",
    "lessThanOrEqual",
    "greaterThan",
    "greaterThanOrEqual",
    "blank",
    "notBlank",
];

fn is_operator(token: &str) -> bool {
    OPERATORS.contains(&token)
}

fn is_join(token: &str) -> bool {
    token == "AND" || token == "OR"
}

fn parse_expression(
    expression: &str,
    column: &Column
) -> Result<(Test, Vec<(Join, Test)>), VariantFilterError> {
    let tokens: Vec<&str> = expression.split('+').collect();
    let mut tests: Vec<Test> = Vec::new();
    let mut joins: Vec<Join> = Vec::new();
    let mut index = 0;
    loop {
        let operator = tokens[index];
        if !is_operator(operator) {
            return Err(invalid(format!("the filter operator `{operator}` is not known")));
        }
        index += 1;
        let value = if operator == "blank" || operator == "notBlank" {
            None
        } else {
            // The value runs to the next `AND` or `OR` that is followed by an operator.
            let start = index;
            while
                index < tokens.len() &&
                !(is_join(tokens[index]) && index + 1 < tokens.len() && is_operator(tokens[index + 1]))
            {
                index += 1;
            }
            if index == start {
                return Err(invalid(format!("the filter operator `{operator}` needs a value")));
            }
            Some(tokens[start..index].join("+"))
        };
        tests.push(compile_test(operator, value.as_deref(), column)?);

        if index >= tokens.len() {
            break;
        }
        if !(is_join(tokens[index]) && index + 1 < tokens.len() && is_operator(tokens[index + 1])) {
            return Err(invalid("the filter expression has text after an operator without a value"));
        }
        joins.push(if tokens[index] == "AND" { Join::And } else { Join::Or });
        index += 1;
    }

    let mut tests = tests.into_iter();
    let first = tests.next().ok_or_else(|| invalid("the filter expression is empty"))?;
    Ok((first, joins.into_iter().zip(tests).collect()))
}

fn column_label(column: &Column) -> &str {
    match column {
        Column::Chromosome => "chromosome",
        Column::StartPosition => "start_position",
        Column::EndPosition => "end_position",
        Column::ReferenceAllele => "reference_allele",
        Column::AltAllele => "alt_allele",
        Column::VariantType => "variant_type",
        Column::General { name, .. } | Column::Specific { name, .. } => name,
    }
}

fn parse_number(operator: &str, value: &str, column: &Column) -> Result<f64, VariantFilterError> {
    value
        .trim()
        .parse::<f64>()
        .map_err(|_| {
            invalid(
                format!("the value of `{operator}` on `{}` is not a number", column_label(column))
            )
        })
}

fn parse_bool(operator: &str, value: &str, column: &Column) -> Result<bool, VariantFilterError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" => Ok(true),
        "false" | "0" => Ok(false),
        _ =>
            Err(
                invalid(
                    format!(
                        "the value of `{operator}` on `{}` is not true or false",
                        column_label(column)
                    )
                )
            ),
    }
}

/// Compiles one operator and its value into a [`Test`] that fits the column.
fn compile_test(
    operator: &str,
    value: Option<&str>,
    column: &Column
) -> Result<Test, VariantFilterError> {
    let class = class_of(column);
    let value_text = value.unwrap_or_default();
    let wrong_column = || {
        invalid(
            format!("the filter operator `{operator}` cannot be used on `{}`", column_label(column))
        )
    };
    match operator {
        "blank" => Ok(Test::Blank),
        "notBlank" => Ok(Test::NotBlank),
        "contains" | "notContains" | "startsWith" | "endsWith" => {
            if !matches!(class, Class::Text | Class::Mixed) {
                return Err(wrong_column());
            }
            let comparison = match operator {
                "contains" => TextCmp::Contains,
                "notContains" => TextCmp::NotContains,
                "startsWith" => TextCmp::StartsWith,
                _ => TextCmp::EndsWith,
            };
            Ok(Test::Text(comparison, value_text.to_owned()))
        }
        "equals" | "notEqual" => {
            let equals = operator == "equals";
            match class {
                Class::Bool =>
                    Ok(Test::Bool {
                        expected: parse_bool(operator, value_text, column)?,
                        negate: !equals,
                    }),
                Class::Number =>
                    Ok(
                        Test::Number(
                            if equals { NumberCmp::Eq } else { NumberCmp::Ne },
                            parse_number(operator, value_text, column)?
                        )
                    ),
                Class::Text | Class::Mixed =>
                    Ok(
                        Test::Text(
                            if equals { TextCmp::Equals } else { TextCmp::NotEqual },
                            value_text.to_owned()
                        )
                    ),
            }
        }
        "lessThan" | "lessThanOrEqual" | "greaterThan" | "greaterThanOrEqual" => {
            if !matches!(class, Class::Number | Class::Mixed) {
                return Err(wrong_column());
            }
            let comparison = match operator {
                "lessThan" => NumberCmp::Lt,
                "lessThanOrEqual" => NumberCmp::Le,
                "greaterThan" => NumberCmp::Gt,
                _ => NumberCmp::Ge,
            };
            Ok(Test::Number(comparison, parse_number(operator, value_text, column)?))
        }
        other => Err(invalid(format!("the filter operator `{other}` is not known"))),
    }
}
