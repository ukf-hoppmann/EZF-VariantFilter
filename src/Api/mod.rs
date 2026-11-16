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
/// - `error_response()` - The one translation from the shared error enum to a plugin endpoint error
///   (public so that it can be tested from `tests/`)
/// - `load_error()` - Converts load errors to plugin endpoint errors (transitional, TASK-018)
/// - `filter_engine_error()` - Converts filter engine errors to plugin endpoint errors (transitional, TASK-019)
use PluginContracts::ApiContract::{
    PluginEndpointError,
    PluginEndpointRequest,
    PluginEndpointResponse,
    PluginKind,
    PluginManifest,
    get,
    post,
};
use crate::{
    Adapters::Reading::Molgen::MolgenSnvSource,
    Application::{
        cache::{ SnvCacheStore, current_cache_response },
        filter_engine::{ FilterEngineError, run_filter },
        filtered_cache::{
            FilteredResultCacheStore,
            FilteredResultEntry,
            settings_fingerprint,
        },
        load::{ SnvLoadError, load_snvs_with },
    },
    Domain::{
        SnvFilter::{ FilterResultResponse, FilterSettings },
        SnvLoad::{ LoadSnvDataRequest, SnvCacheResponse },
        VariantFilterError,
    },
};
use serde::{ Deserialize, Serialize };
use serde_json::{ json, Value };
use std::collections::HashSet;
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

pub(crate) fn handle(
    request: PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    match request.endpoint_id.as_str() {
        "load-snv-data" => load_snv_data(&request, snv_cache),
        "get-snv-cache" => get_snv_cache(&request, snv_cache),
        "filter-snv-data" => filter_snv_data(&request, snv_cache, filtered_result_cache),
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
            PluginEndpointError::bad_request(
                "invalid_snv_request",
                "The SNV load request is invalid",
                error.to_string()
            )
        })?;

    if input.patient_ids.is_empty() {
        return Err(
            PluginEndpointError::bad_request(
                "missing_patient_ids",
                "At least one patient ID is required",
                "patient_ids must not be empty"
            )
        );
    }

    let mut unique = HashSet::with_capacity(input.patient_ids.len());
    if input.patient_ids.iter().any(|patient_id| !unique.insert(*patient_id)) {
        return Err(
            PluginEndpointError::bad_request(
                "duplicate_patient_ids",
                "Patient IDs must not contain duplicates",
                "patient_ids contains at least one duplicate UUID"
            )
        );
    }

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
    ).map_err(load_error)?;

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
    }
}

/// Maps a load failure to a status that matches its kind (R-ERR-2).
fn load_error(error: SnvLoadError) -> PluginEndpointError {
    match &error {
        SnvLoadError::Shared(
            key @ (VariantFilterError::OwnerMismatch { .. } | VariantFilterError::CacheCapacity { .. }),
        ) => error_response(key),
        SnvLoadError::EmptyPatientList =>
            PluginEndpointError::bad_request(
                "missing_patient_ids",
                "At least one patient ID is required",
                error.to_string()
            ),
        SnvLoadError::DuplicatePatientIds =>
            PluginEndpointError::bad_request(
                "duplicate_patient_ids",
                "Patient IDs must not contain duplicates",
                error.to_string()
            ),
        SnvLoadError::Source(_) |
        SnvLoadError::InvalidPayload(_) |
        SnvLoadError::Abort { .. } |
        SnvLoadError::SelectionMismatch |
        SnvLoadError::MissingRawData |
        SnvLoadError::InvalidRawData(_) |
        SnvLoadError::InvalidModel(_) |
        SnvLoadError::Shared(_) =>
            PluginEndpointError::internal(
                "variant_filter_load_failed",
                "The SNV data could not be loaded",
                error.to_string()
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

/// Filters the current session's cached SNV data. Unlike `load_snv_data`/`get_snv_cache`, this
/// Calls the application service directly, matching the other endpoint-local VariantFilter
/// services. No global protocol or user-function enum is involved.
fn filter_snv_data(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let settings: FilterSettings = serde_json
        ::from_slice(&request.body)
        .map_err(|error| {
            PluginEndpointError::bad_request(
                "invalid_filter_settings",
                "The filter settings are invalid",
                error.to_string()
            )
        })?;

    let cache_entry = snv_cache
        .current(&request.principal.session_id)
        .map_err(|error| error_response(&error))?
        .ok_or_else(|| {
            error_response(
                &(VariantFilterError::SnvCacheNotFound {
                    detail: "Load SNV data before filtering it".to_owned(),
                })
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

    let result = run_filter(&cache_entry.dataset, &settings).map_err(filter_engine_error)?;

    let fingerprint = settings_fingerprint(&settings).unwrap_or_default();
    filtered_result_cache
        .publish(FilteredResultEntry {
            session_key: request.principal.session_id.clone(),
            user_id: request.principal.user_id.clone(),
            raw_load_generation: cache_entry.generation,
            settings_fingerprint: fingerprint,
            raw_data: result.raw_data.clone(),
            kept_variant_count: result.kept_variant_count,
            created_at: crate::Application::filtered_cache::now(),
        })
        .map_err(|error| error_response(&error))?;

    let response = FilterResultResponse {
        kept_variant_count: result.kept_variant_count,
        raw_data: serde_json
            ::to_value(&result.raw_data)
            .map_err(|error| {
                PluginEndpointError::internal(
                    "variant_filter_response_serialization_failed",
                    "The filtered result could not be serialized",
                    error.to_string()
                )
            })?,
    };

    PluginEndpointResponse::json(200, &response)
}

fn filter_engine_error(error: FilterEngineError) -> PluginEndpointError {
    PluginEndpointError::bad_request(
        "invalid_filter_request",
        "The filter request could not be evaluated",
        error.to_string()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_exports_only_the_public_snv_routes() {
        let manifest = manifest();

        assert_eq!(manifest.endpoints.len(), 3);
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
