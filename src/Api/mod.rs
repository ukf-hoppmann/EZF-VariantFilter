/// API module for the VariantFilter plugin.
///
/// This module handles the HTTP endpoints for variant filtering operations, including:
/// - Loading SNV (Single Nucleotide Variant) data into session cache
/// - Retrieving cached SNV data
/// - Filtering SNV data based on provided settings
///
/// The module exposes a plugin manifest with endpoint definitions and routes incoming
/// requests to the appropriate handler functions. It manages interaction with internal
/// caches (SNV cache and filtered result cache) and the filter engine, while providing
/// appropriate error handling and validation for all operations.
///
/// # Public Functions
///
/// - `manifest()` - Returns the plugin manifest with endpoint definitions
/// - `handle()` - Routes incoming endpoint requests to the appropriate handler function
///
/// # Private Functions
///
/// - `load_snv_data()` - Loads SNV data for specified patients into session cache
/// - `get_snv_cache()` - Retrieves the current session's cached SNV data
/// - `filter_snv_data()` - Filters cached SNV data based on provided filter settings
/// - `get_snv_table()` - Returns one page of the filtered result for the UI table
/// - `error_response()` - The one translation from the shared error enum to a plugin endpoint error
///   (public so that it can be tested from `tests/`)
use PluginContracts::ApiContract::{
    PluginEndpointError,
    PluginEndpointRequest,
    PluginEndpointResponse,
    PluginKind,
    PluginManifest,
    get,
    post,
};
pub mod table_request;

use crate::{
    Adapters::{ Reading::Molgen::MolgenSnvSource, Settings::FileSettingsSource },
    Application::{
        cache::{ SnvCacheEntry, SnvCacheStore, current_cache_response },
        filter_engine::{ FilterResponseView, run_filter_with },
        filter_tuning::FilterTuning,
        filtered_cache::{
            FilteredResultCacheStore,
            FilteredResultEntry,
            settings_fingerprint,
        },
        load::load_snvs_with,
        settings::{ SETTINGS_FILE_NAME, SettingsFileSource },
        table_view::{ TablePageResponse, build_table_view, parse_table_query },
        table_view_cache::{ TableViewCacheStore, TableViewEntry },
    },
    Domain::{
        SnvFilter::FilterSettings,
        SnvLoad::{ LoadSnvDataRequest, SnvCacheResponse },
        VariantFilterError,
    },
};
use serde::{ Deserialize, Serialize };
use serde_json::{ json, Value };
use std::sync::Arc;
use uuid::Uuid;

const TITLE: &str = "Variant filtering";

#[derive(Default, Debug, Deserialize, Serialize)]
struct LoadRequest {
    patient_ids: Vec<Uuid>,
}

fn load_snv_data_request_example() -> Value {
    json!(LoadRequest {
        patient_ids: vec![Uuid::from_u128(1), Uuid::from_u128(2)],
    })
}

fn filter_snv_data_request_example() -> Value {
    json!(FilterSettings::default())
}

pub(crate) fn manifest() -> PluginManifest {
    let mut manifest = PluginManifest::new(
        "VariantFilter",
        env!("CARGO_PKG_VERSION"),
        PluginKind::Domain
    ).with_description(
        "Provides API endpoints for loading and filtering genetic variant data."
    );

    manifest.endpoints = vec![
        get(
            TITLE,
            "get-snv-cache",
            "/getSnvCache",
            "Returns SNV data cached for the current session",
            None,
            false
        ),
        get(
            TITLE,
            "get-snv-table",
            "/getSnvTable",
            "Returns one page of the filtered SNV data for the UI table",
            Some(
                "filter=<base64 of the table query JSON {\"tablefilterquery\":{\"properties\":{\"sorting\":...,\"filtering\":...,\"startrow\":...,\"endrow\":...}}}>"
            ),
            false
        ),
        post(
            TITLE,
            "filter-snv-data",
            "/filterSnvData",
            "Filters the SNV data cached for the current session",
            None
        )
            .request_body_description(
                "A typed FilterSettings payload (simple, complex, and custom filters) evaluated against the current session's SNV cache"
            )
            .request_body_example(filter_snv_data_request_example()),
        post(
            TITLE,
            "load-snv-data",
            "/loadSnvData",
            "Loads SNV data into the session-related plugin cache",
            None
        )
            .request_body_description(
                "One or more unique patient UUIDs whose SNV data should be loaded into the current session cache"
            )
            .request_body_example(load_snv_data_request_example())
    ];

    manifest
}

/// The settings file in the plugin's directory (wiring of the `SettingsFileSource` port).
pub(crate) fn settings_file_source(plugin_directory: std::path::PathBuf) -> Box<dyn SettingsFileSource> {
    Box::new(FileSettingsSource::new(plugin_directory.join(SETTINGS_FILE_NAME)))
}

pub(crate) fn handle(
    request: PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore,
    table_view_cache: &dyn TableViewCacheStore,
    filter_tuning: &FilterTuning
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    match request.endpoint_id.as_str() {
        "load-snv-data" => load_snv_data(&request, snv_cache),
        "get-snv-cache" => get_snv_cache(&request, snv_cache),
        "filter-snv-data" => filter_snv_data(&request, snv_cache, filtered_result_cache, filter_tuning),
        "get-snv-table" =>
            get_snv_table(&request, snv_cache, filtered_result_cache, table_view_cache, filter_tuning),
        _ => Err(PluginEndpointError::not_supported(&request.endpoint_id)),
    }
}

fn load_snv_data(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let input: LoadRequest = serde_json
        ::from_slice(&request.body)
        .map_err(|error| {
            error_response(&(VariantFilterError::InvalidLoadRequest { detail: error.to_string() }))
        })?;

    let load_request = LoadSnvDataRequest {
        session_key: request.principal.session_id.clone(),
        user_id: request.principal.user_id.clone(),
        patient_ids: input.patient_ids,
    };
    let response = load_snvs_with(
        &MolgenSnvSource,
        snv_cache,
        &load_request,
        &request.principal.user_id
    ).map_err(|error| error_response(&error))?;

    PluginEndpointResponse::json(200, &response)
}

/// The one translation from the shared error enum to status, code, and user message
/// (R-ERR-1). The match has no catch-all arm, so a new entry does not compile without a row.
/// The status and code of every row are part of the API contract.
pub fn error_response(error: &VariantFilterError) -> PluginEndpointError {
    let detail = error.detail().to_owned();
    match error {
        VariantFilterError::OwnerMismatch { .. } =>
            PluginEndpointError::new(
                403,
                "variant_filter_owner_mismatch",
                "The session data does not belong to the authenticated user",
                Some(detail)
            ),
        VariantFilterError::CacheCapacity { .. } =>
            PluginEndpointError::new(
                503,
                "variant_filter_cache_capacity",
                "The cache is temporarily at capacity",
                Some(detail)
            ),
        VariantFilterError::SnvCacheFailed { .. } =>
            PluginEndpointError::internal(
                "variant_filter_cache_failed",
                "The SNV cache could not be read",
                detail
            ),
        VariantFilterError::FilteredCacheFailed { .. } =>
            PluginEndpointError::internal(
                "variant_filter_result_cache_failed",
                "The filtered result could not be cached",
                detail
            ),
        VariantFilterError::LoadFailed { .. } =>
            PluginEndpointError::internal(
                "variant_filter_load_failed",
                "The SNV data could not be loaded",
                detail
            ),
        VariantFilterError::SnvCacheNotFound { .. } =>
            PluginEndpointError::not_found(
                "snv_cache_not_found",
                "No SNV cache exists for the current session",
                detail
            ),
        VariantFilterError::FilteredResultNotFound { .. } =>
            PluginEndpointError::not_found(
                "filtered_result_not_found",
                "No current filtered result exists for the session; run the filter first",
                detail
            ),
        VariantFilterError::InvalidLoadRequest { .. } =>
            PluginEndpointError::bad_request(
                "invalid_snv_request",
                "The SNV load request is invalid",
                detail
            ),
        VariantFilterError::MissingPatientIds { .. } =>
            PluginEndpointError::bad_request(
                "missing_patient_ids",
                "At least one patient ID is required",
                detail
            ),
        VariantFilterError::DuplicatePatientIds { .. } =>
            PluginEndpointError::bad_request(
                "duplicate_patient_ids",
                "Patient IDs must not contain duplicates",
                detail
            ),
        VariantFilterError::InvalidFilterRequest { .. } =>
            PluginEndpointError::bad_request(
                "invalid_filter_request",
                "The filter request could not be evaluated",
                detail
            ),
        VariantFilterError::InvalidFilterBody { .. } =>
            PluginEndpointError::bad_request(
                "invalid_filter_settings",
                "The filter settings are invalid",
                detail
            ),
        VariantFilterError::InvalidTableQuery { .. } =>
            PluginEndpointError::bad_request(
                "invalid_table_query",
                "The table query is invalid",
                detail
            ),
        VariantFilterError::ResponseSerializationFailed { .. } =>
            PluginEndpointError::internal(
                "variant_filter_response_serialization_failed",
                "The filtered result could not be serialized",
                detail
            ),
    }
}

fn get_snv_cache(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let cache: Option<SnvCacheResponse> = current_cache_response(
        snv_cache,
        &request.principal.session_id,
        &request.principal.user_id
    ).map_err(|error| error_response(&error))?;

    match cache {
        Some(cache) => PluginEndpointResponse::json(200, &cache),
        None =>
            Err(
                error_response(
                    &(VariantFilterError::SnvCacheNotFound {
                        detail: "No cache entry is associated with the authenticated session".to_owned(),
                    })
                )
            ),
    }
}

/// The SNV cache entry of the authenticated session. A session without an entry is "not found"
/// (`not_found_detail` tells what to do first); an entry of another user is an owner mismatch
/// (R-SEC-3).
fn owned_snv_entry(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    not_found_detail: &str
) -> Result<SnvCacheEntry, PluginEndpointError> {
    let cache_entry = snv_cache
        .current(&request.principal.session_id)
        .map_err(|error| error_response(&error))?
        .ok_or_else(|| {
            error_response(
                &(VariantFilterError::SnvCacheNotFound { detail: not_found_detail.to_owned() })
            )
        })?;

    if cache_entry.user_id != request.principal.user_id {
        return Err(
            error_response(
                &(VariantFilterError::OwnerMismatch {
                    detail: "SNV cache session owner does not match authenticated user".to_owned(),
                })
            )
        );
    }
    Ok(cache_entry)
}

/// Filters the current session's cached SNV data. Unlike `load_snv_data`/`get_snv_cache`, this
/// Calls the application service directly, matching the other endpoint-local VariantFilter
/// services. No global protocol or user-function enum is involved.
fn filter_snv_data(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore,
    filter_tuning: &FilterTuning
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let settings: FilterSettings = serde_json
        ::from_slice(&request.body)
        .map_err(|error| {
            error_response(&(VariantFilterError::InvalidFilterBody { detail: error.to_string() }))
        })?;

    let cache_entry = owned_snv_entry(request, snv_cache, "Load SNV data before filtering it")?;

    let result = run_filter_with(&cache_entry.dataset, &cache_entry.lookups, &settings, filter_tuning).map_err(|error| error_response(&error))?;

    let fingerprint = settings_fingerprint(&settings).unwrap_or_default();
    filtered_result_cache
        .publish(FilteredResultEntry {
            session_key: request.principal.session_id.clone(),
            user_id: request.principal.user_id.clone(),
            raw_load_generation: cache_entry.generation,
            settings_fingerprint: fingerprint,
            occurrence_ids: result.occurrence_ids.clone(),
            kept_variant_count: result.kept_variant_count,
            created_at: crate::Application::filtered_cache::now(),
        })
        .map_err(|error| error_response(&error))?;

    // The response is written straight from the cached dataset and the surviving ids (R-CACHE-1):
    // no trimmed copy and no intermediate JSON tree.
    let response = FilterResponseView::new(&cache_entry.dataset, &cache_entry.lookups, &result.occurrence_ids).map_err(
        |error| error_response(&error)
    )?;

    PluginEndpointResponse::json(200, &response)
}

/// One page of the filtered result for the UI table (`TASK-010`).
///
/// The table query (filter and sort of the table, rows asked for) comes from the `filter` query
/// parameter. The table view, the ordered ids of the filtered result after the table's own filter
/// and sort, is read from the table view cache when it was built for the same load, filtered
/// result, and table query; otherwise it is built from the filtered result in this request and
/// replaces the view of the session. The page is written from the cached dataset by the ids of
/// the requested rows (R-CACHE-1).
fn get_snv_table(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore,
    table_view_cache: &dyn TableViewCacheStore,
    filter_tuning: &FilterTuning
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let session = &request.principal.session_id;
    let user = &request.principal.user_id;

    let root = table_request::decode_table_query(request.raw_query.as_deref()).map_err(|error|
        error_response(&error)
    )?;
    let cache_entry = owned_snv_entry(request, snv_cache, "Load SNV data before asking for a table page")?;
    let query = parse_table_query(&root, &cache_entry.lookups).map_err(|error| error_response(&error))?;

    // A filtered result of another load generation counts as not found (R-CACHE-3).
    let filtered = filtered_result_cache
        .current_for_generation(session, user, cache_entry.generation)
        .map_err(|error| error_response(&error))?
        .ok_or_else(|| {
            error_response(
                &(VariantFilterError::FilteredResultNotFound {
                    detail: "No filter has been run for the current SNV data".to_owned(),
                })
            )
        })?;

    let query_fingerprint = query.fingerprint();
    let existing = table_view_cache
        .current_matching(
            session,
            user,
            cache_entry.generation,
            &filtered.settings_fingerprint,
            &query_fingerprint
        )
        .map_err(|error| error_response(&error))?;
    let view: Arc<Vec<Uuid>> = match existing {
        Some(entry) => entry.occurrence_ids,
        None => {
            // No lock is held while the view is built (R-CONC-1).
            let ids = Arc::new(
                build_table_view(
                    &cache_entry.dataset,
                    &cache_entry.lookups,
                    &filtered.occurrence_ids,
                    &query,
                    filter_tuning
                )
            );
            table_view_cache
                .publish(TableViewEntry {
                    session_key: session.clone(),
                    user_id: user.clone(),
                    raw_load_generation: cache_entry.generation,
                    filtered_fingerprint: filtered.settings_fingerprint.clone(),
                    query_fingerprint,
                    occurrence_ids: Arc::clone(&ids),
                    created_at: crate::Application::filtered_cache::now(),
                })
                .map_err(|error| error_response(&error))?;
            ids
        }
    };

    let response = TablePageResponse::new(&cache_entry.dataset, &cache_entry.lookups, &view, query.range).map_err(
        |error| error_response(&error)
    )?;
    PluginEndpointResponse::json(200, &response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_exports_only_the_public_snv_routes() {
        let manifest = manifest();

        assert_eq!(manifest.endpoints.len(), 4);
        assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvTable"));
        let load_endpoint = manifest.endpoints
            .iter()
            .find(|endpoint| endpoint.path == "/loadSnvData")
            .expect("load endpoint is missing");
        assert!(manifest.endpoints.iter().any(|endpoint| endpoint.path == "/getSnvCache"));

        let filter_endpoint = manifest.endpoints
            .iter()
            .find(|endpoint| endpoint.path == "/filterSnvData")
            .expect("filter endpoint is missing");
        let filter_request_body = filter_endpoint.request_body
            .as_ref()
            .expect("filter request body is missing");
        let filter_example = filter_request_body.example
            .as_ref()
            .expect("filter request example is missing");
        let parsed_filter_settings: FilterSettings = serde_json
            ::from_value(filter_example.clone())
            .expect("filter request example does not match FilterSettings");
        assert_eq!(parsed_filter_settings.custom_filters.len(), 0);

        let request_body = load_endpoint.request_body.as_ref().expect("request body is missing");
        let example = request_body.example.as_ref().expect("request example is missing");
        let parsed: LoadRequest = serde_json
            ::from_value(example.clone())
            .expect("request example does not match LoadRequest");
        assert_eq!(parsed.patient_ids.len(), 2);
        assert!(
            manifest.endpoints
                .iter()
                .all(|endpoint| !endpoint.id.to_ascii_lowercase().contains("clear"))
        );
    }
}
