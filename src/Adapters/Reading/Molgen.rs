//! Molgen persistence adapter for the VariantFilter SNV source port.

use crate::Application::{ analyses::PatientAnalysesSource, load::SnvLoadSource };
use crate::Domain::{ SnvLoad::{ AnalysisSelection, PatientAnalysis }, VariantFilterError };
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
const ANALYSES_QUERY: &str = "patient_analyses.sql";

fn failed(detail: String) -> VariantFilterError {
    VariantFilterError::LoadFailed { detail }
}

#[derive(Debug, Default)]
pub struct MolgenSnvSource;

impl SnvLoadSource for MolgenSnvSource {
    fn load(
        &self,
        _user_id: &str,
        selections: &[AnalysisSelection]
    ) -> Result<String, VariantFilterError> {
        let encoded_selections = serde_json
            ::to_string(selections)
            .map_err(|error| failed(format!("SNV query unavailable: {error}")))?;

        let statement = read_sql_asset::<SqlAssets>(SNV_QUERY).ok_or_else(|| {
            failed(format!("SNV query unavailable: MolgenDB SQL asset '{SNV_QUERY}' is missing"))
        })?;

        let request = DatabaseRequest::Query(QueryRequest {
            statement,
            parameters: vec![DatabaseParameter::new(DatabaseValue::Text(encoded_selections))],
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

fn analyses_failed(detail: String) -> VariantFilterError {
    VariantFilterError::AnalysisListFailed { detail }
}

/// Reads the analyses of a patient with `sql/patient_analyses.sql`: one column `payload` with a
/// JSON array, the patient id as text parameter `@p1`.
#[derive(Debug, Default)]
pub struct MolgenPatientAnalysesSource;

impl PatientAnalysesSource for MolgenPatientAnalysesSource {
    fn analyses_of(
        &self,
        _user_id: &str,
        patient_id: Uuid
    ) -> Result<Vec<PatientAnalysis>, VariantFilterError> {
        let statement = read_sql_asset::<SqlAssets>(ANALYSES_QUERY).ok_or_else(|| {
            analyses_failed(
                format!("analyses query unavailable: MolgenDB SQL asset '{ANALYSES_QUERY}' is missing")
            )
        })?;

        let request = DatabaseRequest::Query(QueryRequest {
            statement,
            parameters: vec![DatabaseParameter::new(DatabaseValue::Text(patient_id.to_string()))],
            columns: vec![ResultColumn::new("payload", DatabaseType::Text)],
        });

        let result_set = PluginContracts::ApiContract::execute_database_query(
            request,
            "Patient analyses"
        ).map_err(|error| analyses_failed(format!("analyses database query failed: {error}")))?;
        let invalid = |message: &str| analyses_failed(format!("analyses query result is invalid: {message}"));
        let row = result_set.rows.first().ok_or_else(|| invalid("payload was not returned"))?;
        let payload = match row.get("payload") {
            Some(DatabaseValue::Text(payload)) => payload,
            Some(DatabaseValue::Null(_)) => return Err(invalid("payload is NULL")),
            Some(_) => return Err(invalid("payload has an unexpected database type")),
            None => return Err(invalid("payload column is missing")),
        };
        serde_json
            ::from_str(payload)
            .map_err(|error| invalid(&format!("payload is not a list of analyses: {error}")))
    }
}
