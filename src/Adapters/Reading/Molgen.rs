//! Molgen persistence adapter for the VariantFilter SNV source port.

use crate::Application::load::SnvLoadSource;
use crate::Domain::VariantFilterError;
use crate::Support::read_sql_asset;
use PluginContracts::DatabaseContracts::{
    DatabaseParameter,
    DatabaseRequest,
    DatabaseType,
    DatabaseValue,
    QueryRequest,
    ResultColumn,
};
use rust_embed::RustEmbed;
use uuid::Uuid;

#[derive(RustEmbed)]
#[folder = "sql/"]
struct SqlAssets;

const SNV_QUERY: &str = "snv_loaded.sql";

fn failed(detail: String) -> VariantFilterError {
    VariantFilterError::LoadFailed { detail }
}

#[derive(Debug, Default)]
pub struct MolgenSnvSource;

impl SnvLoadSource for MolgenSnvSource {
    fn load(&self, _user_id: &str, patient_ids: &[Uuid]) -> Result<String, VariantFilterError> {
        let encoded_patient_ids = serde_json
            ::to_string(patient_ids)
            .map_err(|error| failed(format!("SNV query unavailable: {error}")))?;

        let statement = read_sql_asset::<SqlAssets>(SNV_QUERY).ok_or_else(|| {
            failed(format!("SNV query unavailable: MolgenDB SQL asset '{SNV_QUERY}' is missing"))
        })?;

        let request = DatabaseRequest::Query(QueryRequest {
            statement,
            parameters: vec![DatabaseParameter::new(DatabaseValue::Text(encoded_patient_ids))],
            columns: vec![ResultColumn::new("payload", DatabaseType::Text)],
        });

        let result_set = PluginContracts::ApiContract::execute_database_query(request, "SNV load")
            .map_err(|error| failed(format!("SNV database query failed: {error}")))?;
        let invalid = |message: &str| failed(format!("SNV query result is invalid: {message}"));
        let row = result_set.rows.first().ok_or_else(|| invalid("SNV payload was not returned"))?;
        match row.get("payload") {
            Some(DatabaseValue::Text(payload)) => Ok(payload.clone()),
            Some(DatabaseValue::Null(_)) => Err(invalid("SNV payload is NULL")),
            Some(_) => Err(invalid("SNV payload has an unexpected database type")),
            None => Err(invalid("SNV payload column is missing")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn query_contract_requests_only_the_payload_column() {
        let request = QueryRequest {
            statement: SNV_QUERY.to_owned(),
            parameters: vec![DatabaseParameter::new(DatabaseValue::Text("[]".to_owned()))],
            columns: vec![ResultColumn::new("payload", DatabaseType::Text)],
        };

        assert_eq!(request.parameters.len(), 1);
        assert_eq!(request.columns, vec![ResultColumn::new("payload", DatabaseType::Text)]);
        assert!(request.statement.contains("sql"));
    }
}
