//! Unit tests of the table view (`Application/table_view`, `TASK-010`): the table query, the
//! column access with its sort keys, and the build of the ordered id list.
#[allow(dead_code)]
#[path = "../../../helpers/filter_fixtures.rs"]
mod common;

mod build;
mod columns;
mod page;
mod query;

use uuid::Uuid;
use VariantFilter::{
    Application::table_view::{ TableQuery, parse_table_query },
    Domain::{ SnvLookups, VariantFilterError },
    Domain::SnvFilter::TableFilterRoot,
};

/// The table query of the UI (`ezf-ui`: `tablefilterquery` with sorting, filtering, and rows).
pub fn root(value: serde_json::Value) -> TableFilterRoot {
    serde_json::from_value(value).expect("the JSON has the shape of the table query")
}

pub fn parse(
    value: serde_json::Value,
    lookups: &SnvLookups
) -> Result<TableQuery, VariantFilterError> {
    parse_table_query(&root(value), lookups)
}

/// A query with one filter column and no sort, as the UI builds it.
pub fn filter_query(column: &serde_json::Value, expression: &str) -> serde_json::Value {
    serde_json::json!({
        "tablefilterquery": {
            "type": "object",
            "properties": {
                "sorting": null,
                "filtering": {
                    "type": "object",
                    "description": "",
                    "conjunctions": [],
                    "columns": [
                        { "type": "name", "table": "patients", "pivot": column, "expression": expression }
                    ]
                },
                "startrow": null,
                "endrow": null
            },
            "required": []
        }
    })
}

/// A query with only a sort.
pub fn sort_query(column: &serde_json::Value, order: &str) -> serde_json::Value {
    serde_json::json!({
        "tablefilterquery": {
            "type": "object",
            "properties": {
                "sorting": { "type": "name", "column": column, "order": order },
                "filtering": { "type": "object", "description": "", "conjunctions": [], "columns": [] },
                "startrow": null,
                "endrow": null
            },
            "required": []
        }
    })
}

/// A column path from its members, as `path` of the column definition names it.
pub fn path(members: &[&str]) -> serde_json::Value {
    serde_json::json!(members)
}

/// The path of the column `name` of the first patient a `FixtureBuilder` adds (its id is 1): a
/// built-in column is `["variant", <name>]`, a patient-specific annotation (by the test
/// configuration) `["specific", <patient>, <name>]`, any other annotation `["general", <name>]`.
pub fn col(name: &str) -> serde_json::Value {
    column(Uuid::from_u128(1), name)
}

/// Like [`col`] for the patient `patient`.
pub fn column(patient: Uuid, name: &str) -> serde_json::Value {
    const BUILT_IN: [&str; 6] = ["chromosome", "start_position", "end_position", "reference_allele", "alt_allele", "variant_type"];
    if BUILT_IN.contains(&name) {
        serde_json::json!(["variant", name])
    } else if common::test_patient_specific().is_specific(name) {
        serde_json::json!(["specific", patient.to_string(), name])
    } else {
        serde_json::json!(["general", name])
    }
}
