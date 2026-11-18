//! The shape of the body of `POST /filterSnvData`, as the tests read it back.
use schemars::JsonSchema;
use serde::{ Deserialize, Serialize };
use serde_json::Value;

#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FilterResultResponse {
    pub kept_variant_count: usize,
    pub raw_data: Value,
}
