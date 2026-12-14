/// API module for the VariantFilter plugin.
///
/// This module handles the HTTP endpoints for variant filtering operations, including:
/// - Loading SNV (Single Nucleotide Variant) data into session cache
/// - Retrieving cached SNV data
/// - Filtering SNV data based on provided settings
///
/// The module exposes a plugin manifest with endpoint definitions and routes incoming
/// requests to the appropriate handler functions. It manages interaction with internal
/// sub-caches of the session cache (`raw`, `filtered`, `table_view`) and the filter engine, while providing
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
/// - `filter_snv_data()` - Filters cached SNV data based on provided filter settings
/// - `get_snv_state()` - Returns what the session holds: loaded patients, applied filter, loading
/// - `get_snv_columns()` - Returns the columns of the UI table of the loaded data
/// - `get_snv_table()` - Returns one page of the UI table: all loaded variants, or the filtered ones
/// - `error_response()` - The one translation from the shared error enum to a plugin endpoint error
///   (public so that it can be tested from `tests/`)
use PluginContracts::ApiContract::{
    PluginCancellation,
    PluginEndpointDisplayBehavior as Behavior,
    PluginEndpointDisplayHandling,
    PluginEndpointDisplaySeverity as Severity,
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
    Adapters::{
        Reading::{
            Demo::{ DemoPatientAnalysesSource, DemoSnvSource },
            Molgen::{ MolgenPatientAnalysesSource, MolgenSnvSource },
        },
        Settings::FileSettingsSource,
    },
    Application::{
        analyses::{ PatientAnalysesSource, list_patient_analyses },
        cache::{ SnvCacheEntry, SnvCacheStore },
        cancellation::CancellationProbe,
        filter_engine::{ FilterResponseView, run_filter_with },
        filter_tuning::FilterTuning,
        filtered_cache::{
            FilteredResultCacheStore,
            FilteredResultEntry,
            settings_fingerprint,
        },
        load::{ SnvLoadSource, load_snvs_with },
        session_state::build_state_response,
        settings::{ DataSourceKind, SETTINGS_FILE_NAME, SettingsFileSource },
        state_cache::StateCacheStore,
        table_view::{
            TablePageResponse,
            TableSource,
            build_table_view,
            filtered_rows,
            loaded_rows,
            parse_table_query,
        },
        table_view_cache::{ TableViewCacheStore, TableViewEntry },
    },
    Domain::{
        PatientSpecificNames,
        SnvFilter::{ AppliedFilter, FilterSettings },
        SnvLoad::{ AnalysisSelection, LoadSnvDataRequest, SnvColumnsResponse },
        VariantFilterError,
    },
};
use serde::{ Deserialize, Serialize };
use serde_json::{ json, Value };
use std::sync::Arc;
use uuid::Uuid;

/// Adapter of the host's cancellation token to the `CancellationProbe` port of `Application`.
struct HostCancellation<'a>(&'a PluginCancellation);

impl CancellationProbe for HostCancellation<'_> {
    fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }
}

const TITLE: &str = "Variant filtering";

/// The body of `POST /loadSnvData`: the chosen analysis of each patient. Both ids of a pair are
/// required; a body with other fields (for example the former `patient_ids`) is invalid.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct LoadRequest {
    selections: Vec<LoadSelection>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct LoadSelection {
    patient_id: Uuid,
    analysis_id: Uuid,
}

fn load_snv_data_request_example() -> Value {
    json!(LoadRequest {
        selections: vec![
            LoadSelection { patient_id: Uuid::from_u128(1), analysis_id: Uuid::from_u128(11) },
            LoadSelection { patient_id: Uuid::from_u128(2), analysis_id: Uuid::from_u128(12) },
        ],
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
            "get-snv-state",
            "/getSnvState",
            "Returns what the current session holds: the loaded patients and the filter that was applied last",
            None,
            false
        ).authenticated_only(),
        get(
            TITLE,
            "get-snv-table",
            "/getSnvTable",
            "Returns one page of the SNV table (one row per variant): the loaded or the filtered variants",
            Some(
                "filter=<base64 of the table query JSON {\"tablefilterquery\":{\"properties\":{\"sorting\":...,\"filtering\":...,\"startrow\":...,\"endrow\":...}}}>"
            ),
            false
        ).authenticated_only(),
        get(
            TITLE,
            "get-snv-columns",
            "/getSnvColumns",
            "Returns the columns of the SNV table of the loaded data (path, group, label, type) with the load generation; ask once per load generation, before the first page",
            None,
            false
        ).authenticated_only(),
        get(
            TITLE,
            "get-patient-analyses",
            "/getPatientAnalyses",
            "Returns the analyses of one patient (newest first) with pipeline, reference genome, samples, and whether SNV data exist, so that one can be chosen for loading",
            Some("patient_id=<uuid>"),
            false
        ).authenticated_only(),
        post(
            TITLE,
            "filter-snv-data",
            "/filterSnvData",
            "Filters the SNV data cached for the current session",
            None
        )
            .authenticated_only()
            .request_body_description(
                "A typed FilterSettings payload (simple, complex, and custom filters) evaluated against the current session's SNV cache, or null to reset the session to the loaded variants"
            )
            .request_body_example(filter_snv_data_request_example()),
        post(
            TITLE,
            "load-snv-data",
            "/loadSnvData",
            "Loads the chosen analysis of each given patient into the session-related plugin cache",
            None
        )
            .authenticated_only()
            .request_body_description(
                "selections: one or more pairs of patient_id and analysis_id (both UUIDs, each patient once); the chosen analyses are loaded into the current session cache. Offer the analyses with GET /getPatientAnalyses"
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
    state_cache: &dyn StateCacheStore,
    filter_tuning: &FilterTuning,
    patient_specific: &Result<PatientSpecificNames, String>,
    data_source: DataSourceKind,
    cancellation: &PluginCancellation
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    // Without a usable list of patient-specific annotations no endpoint can give a correct
    // answer, so every endpoint reports the same configuration error until the file is fixed.
    let specific = match patient_specific {
        Ok(specific) => specific,
        Err(reason) => {
            return Err(
                error_response(&(VariantFilterError::ConfigurationInvalid { detail: reason.clone() }))
            );
        }
    };
    match request.endpoint_id.as_str() {
        "load-snv-data" =>
            load_snv_data(&request, snv_cache, specific, data_source, &HostCancellation(cancellation)),
        "filter-snv-data" =>
            filter_snv_data(&request, snv_cache, filtered_result_cache, state_cache, filter_tuning),
        "get-snv-state" => get_snv_state(&request, state_cache),
        "get-snv-columns" => get_snv_columns(&request, snv_cache),
        "get-patient-analyses" => get_patient_analyses(&request, data_source),
        "get-snv-table" =>
            get_snv_table(
                &request,
                snv_cache,
                filtered_result_cache,
                table_view_cache,
                state_cache,
                filter_tuning
            ),
        other =>
            Err(
                error_response(
                    &(VariantFilterError::EndpointNotSupported {
                        detail: format!("Unknown endpoint id '{other}'"),
                    })
                )
            ),
    }
}

/// What the session holds now (`STORY-007`). Always 200 except for the owner mismatch: nothing
/// loaded, an expired cache, and a first load in progress are answers, not errors. The body holds
/// facts only, never patient or variant data in an error detail (R-SEC-2).
fn get_snv_state(
    request: &PluginEndpointRequest,
    state_cache: &dyn StateCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let snapshot = state_cache
        .snapshot(&request.principal.session_id, &request.principal.user_id)
        .map_err(|error| error_response(&error))?;
    let response = build_state_response(snapshot).map_err(|error| error_response(&error))?;
    PluginEndpointResponse::json(200, &response)
}

/// The columns of the table (`TASK-052`). The definition was built when the dataset was loaded
/// (R-CACHE-4); this only reads it from the cache entry and writes it. Errors: no dataset (404),
/// a dataset of another user (403).
fn get_snv_columns(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let cache_entry = owned_snv_entry(request, snv_cache, "Load SNV data before asking for its columns")?;
    let response = SnvColumnsResponse {
        generation: cache_entry.generation,
        columns: cache_entry.lookups.columns().as_slice(),
    };
    PluginEndpointResponse::json(200, &response)
}

/// The analyses of one patient (`TASK-049`). Read only: no cache is read or written. The only
/// work before the one database call is reading the query parameter; the cancellation was checked
/// before the handler ran (R-CONC-5).
fn get_patient_analyses(
    request: &PluginEndpointRequest,
    data_source: DataSourceKind
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let patient_id = patient_id_from_query(request.raw_query.as_deref()).map_err(|error|
        error_response(&error)
    )?;
    // Wiring of the `PatientAnalysesSource` port: the database, or the demo data.
    let source: &dyn PatientAnalysesSource = match data_source {
        DataSourceKind::Database => &MolgenPatientAnalysesSource,
        DataSourceKind::Demo => &DemoPatientAnalysesSource,
    };
    let response = list_patient_analyses(source, &request.principal.user_id, patient_id).map_err(
        |error| error_response(&error)
    )?;
    PluginEndpointResponse::json(200, &response)
}

/// The value of `patient_id` in the raw query: a UUID, else `InvalidPatientId`.
fn patient_id_from_query(raw_query: Option<&str>) -> Result<Uuid, VariantFilterError> {
    let invalid = |detail: &str| VariantFilterError::InvalidPatientId { detail: detail.to_owned() };
    let value = raw_query
        .unwrap_or("")
        .split('&')
        .find_map(|pair| pair.strip_prefix("patient_id="))
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("the query parameter 'patient_id' is missing or empty"))?;
    Uuid::parse_str(value).map_err(|_| invalid("the query parameter 'patient_id' is not a UUID"))
}

fn load_snv_data(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    specific: &PatientSpecificNames,
    data_source: DataSourceKind,
    cancel: &dyn CancellationProbe
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let input: LoadRequest = serde_json
        ::from_slice(&request.body)
        .map_err(|error| {
            error_response(&(VariantFilterError::InvalidLoadRequest { detail: error.to_string() }))
        })?;

    let load_request = LoadSnvDataRequest {
        session_key: request.principal.session_id.clone(),
        user_id: request.principal.user_id.clone(),
        selections: input.selections
            .into_iter()
            .map(|pair| AnalysisSelection {
                patient_id: pair.patient_id,
                analysis_id: pair.analysis_id,
            })
            .collect(),
    };
    // Wiring of the `SnvLoadSource` port: the database, or the demo data (`data_source.mode`).
    let source: &dyn SnvLoadSource = match data_source {
        DataSourceKind::Database => &MolgenSnvSource,
        DataSourceKind::Demo => &DemoSnvSource,
    };
    let response = load_snvs_with(
        source,
        snv_cache,
        &load_request,
        &request.principal.user_id,
        specific,
        cancel
    ).map_err(|error| error_response(&error))?;

    PluginEndpointResponse::json(200, &response)
}

/// One row of the translation: status, code, user message, severity, and behavior are all
/// required, so an entry cannot be added without a display hint (R-ERR-5). `permanent` needs a
/// reason in the spec of the entry.
fn answer(
    status: u16,
    code: &str,
    user_message: &str,
    severity: Severity,
    behavior: Behavior,
    detail: String
) -> PluginEndpointError {
    PluginEndpointError::new(status, code, user_message, Some(detail)).with_display_handling(
        PluginEndpointDisplayHandling { severity, behavior }
    )
}

/// The answer for a call that the host cancelled before the endpoint started. `lib.rs` may not
/// reference `Domain`, so it asks `Api`, which builds the entry and translates it (R-ERR-1).
pub(crate) fn cancelled_response() -> PluginEndpointError {
    error_response(
        &(VariantFilterError::Cancelled { detail: "cancelled before the endpoint started".to_owned() })
    )
}

/// The one translation from the shared error enum to status, code, user message, and display
/// hint (R-ERR-1, R-ERR-5). The match has no catch-all arm and every row gives all five values
/// through `answer`, so a new entry does not compile without a complete row. The status and code
/// of every row are part of the API contract.
pub fn error_response(error: &VariantFilterError) -> PluginEndpointError {
    let detail = error.detail().to_owned();
    match error {
        VariantFilterError::OwnerMismatch { .. } =>
            answer(
                403,
                "variant_filter_owner_mismatch",
                "The session data does not belong to the authenticated user",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::CacheCapacity { .. } =>
            answer(
                503,
                "variant_filter_cache_capacity",
                "The cache is temporarily at capacity",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::SnvCacheFailed { .. } =>
            answer(
                500,
                "variant_filter_cache_failed",
                "The SNV cache could not be read",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::FilteredCacheFailed { .. } =>
            answer(
                500,
                "variant_filter_result_cache_failed",
                "The filtered result could not be cached",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::LoadFailed { .. } =>
            answer(
                500,
                "variant_filter_load_failed",
                "The SNV data could not be loaded",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::SnvCacheNotFound { .. } =>
            answer(
                404,
                "snv_cache_not_found",
                "No SNV cache exists for the current session",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::InvalidLoadRequest { .. } =>
            answer(
                400,
                "invalid_snv_request",
                "The SNV load request is invalid",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::MissingPatientIds { .. } =>
            answer(
                400,
                "missing_patient_ids",
                "At least one patient ID is required",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::DuplicatePatientIds { .. } =>
            answer(
                400,
                "duplicate_patient_ids",
                "Patient IDs must not contain duplicates",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::AnalysisNotOfPatient { .. } =>
            answer(
                400,
                "analysis_not_of_patient",
                "The selected analysis does not belong to the patient",
                Severity::Warning,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::AnalysisWithoutSnvData { .. } =>
            answer(
                400,
                "analysis_without_snv_data",
                "The selected analysis has no SNV data",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::InvalidFilterRequest { .. } =>
            answer(
                400,
                "invalid_filter_request",
                "The filter request could not be evaluated",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::InvalidFilterBody { .. } =>
            answer(
                400,
                "invalid_filter_settings",
                "The filter settings are invalid",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::InvalidTableQuery { .. } =>
            answer(
                400,
                "invalid_table_query",
                "The table query is invalid",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::InvalidPatientId { .. } =>
            answer(
                400,
                "invalid_patient_id",
                "A valid patient ID is required",
                Severity::Warning,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::AnalysisListFailed { .. } =>
            answer(
                500,
                "variant_filter_analysis_list_failed",
                "The analyses of the patient could not be read",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::ResponseSerializationFailed { .. } =>
            answer(
                500,
                "variant_filter_response_serialization_failed",
                "The filtered result could not be serialized",
                Severity::Error,
                Behavior::Dismissable,
                detail
            ),
        VariantFilterError::ConfigurationInvalid { .. } =>
            answer(
                500,
                "variant_filter_configuration_invalid",
                "The plugin configuration is invalid; the operator has to correct VariantFilter.config.json",
                Severity::Error,
                Behavior::Permanent,
                detail
            ),
        VariantFilterError::Cancelled { .. } =>
            answer(
                499,
                "plugin_cancelled",
                "plugin call cancelled",
                Severity::Info,
                Behavior::Transient,
                detail
            ),
        VariantFilterError::EndpointNotSupported { .. } =>
            answer(
                404,
                "plugin_endpoint_not_supported",
                "The plugin endpoint is not supported",
                Severity::Error,
                Behavior::Dismissable,
                detail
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

/// Filters the current session's cached SNV data. The handler validates the typed request,
/// resolves the session-owned cache entry, and delegates filter execution to the application
/// filter engine. No global protocol or user-function enum is involved.
///
/// A body of `null` is the reset (`TASK-042`): the applied filter and the filtered result of the
/// session are dropped, so the table shows the source `loaded` again, and the answer is the one
/// of a filter run with `source: loaded` and the first occurrences of every loaded variant.
fn filter_snv_data(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore,
    state_cache: &dyn StateCacheStore,
    filter_tuning: &FilterTuning
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let settings: Option<FilterSettings> = serde_json
        ::from_slice(&request.body)
        .map_err(|error| {
            error_response(&(VariantFilterError::InvalidFilterBody { detail: error.to_string() }))
        })?;

    let cache_entry = owned_snv_entry(request, snv_cache, "Load SNV data before filtering it")?;
    let session = &request.principal.session_id;
    let user = &request.principal.user_id;

    let Some(settings) = settings else {
        let occurrences: Vec<Uuid> = cache_entry.lookups
            .patients()
            .iter()
            .flat_map(|patient| cache_entry.lookups.occurrences_of_patient(patient))
            .collect();
        let response = {
            let view = FilterResponseView::new(
                &cache_entry.dataset,
                &cache_entry.lookups,
                TableSource::Loaded,
                &occurrences
            ).map_err(|error| error_response(&error))?;
            PluginEndpointResponse::json(200, &view)?
        };
        state_cache.clear_applied_filter(session, user).map_err(|error| error_response(&error))?;
        filtered_result_cache.clear(session).map_err(|error| error_response(&error))?;
        return Ok(response);
    };

    let result = run_filter_with(&cache_entry.dataset, &cache_entry.lookups, &settings, filter_tuning).map_err(|error| error_response(&error))?;

    // The response is built first: a run that fails here changes nothing in the session. It is
    // written straight from the cached dataset and the surviving ids (R-CACHE-1): no trimmed copy
    // and no intermediate JSON tree.
    let response = {
        let view = FilterResponseView::new(
            &cache_entry.dataset,
            &cache_entry.lookups,
            TableSource::Filtered,
            &result.occurrence_ids
        ).map_err(|error| error_response(&error))?;
        PluginEndpointResponse::json(200, &view)?
    };

    // Result and applied filter are published together, under one lock (R-CACHE-6).
    let applied_at = crate::Application::filtered_cache::now();
    let applied = AppliedFilter {
        kept_variant_count: result.kept_variant_count,
        applied_at,
        settings,
    };
    let fingerprint = settings_fingerprint(&applied.settings).unwrap_or_default();
    filtered_result_cache
        .publish_with_applied(
            FilteredResultEntry {
                session_key: session.clone(),
                user_id: user.clone(),
                raw_load_generation: cache_entry.generation,
                settings_fingerprint: fingerprint,
                occurrence_ids: result.occurrence_ids,
                kept_variant_count: result.kept_variant_count,
                created_at: applied_at,
            },
            applied
        )
        .map_err(|error| error_response(&error))?;

    Ok(response)
}

/// One page of the table (`TASK-010`, `TASK-042`). A row is a variant.
///
/// The source follows the session state, not the request: without applied filter settings it is
/// `loaded` (every loaded variant), with them `filtered` (the variants of the filtered result,
/// which is built again from the settings if it has expired). The table query (filter and sort of
/// the table, rows asked for) comes from the `filter` query parameter. The table view, the ordered
/// rows after the table's own filter and sort, is read from the `table_view` sub-cache when it was
/// built for the same load, source, and table query; otherwise it is built in this request and
/// replaces the view of the session. The page is written from the cached dataset by the ids of
/// the requested rows (R-CACHE-1).
fn get_snv_table(
    request: &PluginEndpointRequest,
    snv_cache: &dyn SnvCacheStore,
    filtered_result_cache: &dyn FilteredResultCacheStore,
    table_view_cache: &dyn TableViewCacheStore,
    state_cache: &dyn StateCacheStore,
    filter_tuning: &FilterTuning
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let session = &request.principal.session_id;
    let user = &request.principal.user_id;

    let root = table_request::decode_table_query(request.raw_query.as_deref()).map_err(|error|
        error_response(&error)
    )?;
    let cache_entry = owned_snv_entry(request, snv_cache, "Load SNV data before asking for a table page")?;
    let query = parse_table_query(&root, &cache_entry.lookups).map_err(|error| error_response(&error))?;

    let applied = state_cache
        .current(session, user)
        .map_err(|error| error_response(&error))?
        .and_then(|state| state.filter);
    let (source, source_key) = match &applied {
        None => (TableSource::Loaded, LOADED_SOURCE_KEY.to_owned()),
        Some(applied) =>
            (TableSource::Filtered, settings_fingerprint(&applied.settings).unwrap_or_default()),
    };

    let query_fingerprint = query.fingerprint();
    let existing = table_view_cache
        .current_matching(session, user, cache_entry.generation, &source_key, &query_fingerprint)
        .map_err(|error| error_response(&error))?;
    let view: Arc<Vec<Uuid>> = match existing {
        Some(entry) => entry.row_ids,
        None => {
            // No lock is held while the rows or the view are built (R-CONC-1).
            let rows = match &applied {
                None => loaded_rows(&cache_entry.lookups),
                Some(applied) => {
                    // A filtered result of another load generation counts as not found
                    // (R-CACHE-3); a missing one is built again from the applied settings.
                    let existing = filtered_result_cache
                        .current_for_generation(session, user, cache_entry.generation)
                        .map_err(|error| error_response(&error))?;
                    let occurrence_ids = match existing {
                        Some(filtered) if filtered.settings_fingerprint == source_key => filtered.occurrence_ids,
                        _ => {
                            let result = run_filter_with(
                                &cache_entry.dataset,
                                &cache_entry.lookups,
                                &applied.settings,
                                filter_tuning
                            ).map_err(|error| error_response(&error))?;
                            filtered_result_cache
                                .publish(FilteredResultEntry {
                                    session_key: session.clone(),
                                    user_id: user.clone(),
                                    raw_load_generation: cache_entry.generation,
                                    settings_fingerprint: source_key.clone(),
                                    occurrence_ids: result.occurrence_ids.clone(),
                                    kept_variant_count: result.kept_variant_count,
                                    created_at: crate::Application::filtered_cache::now(),
                                })
                                .map_err(|error| error_response(&error))?;
                            result.occurrence_ids
                        }
                    };
                    filtered_rows(&cache_entry.lookups, &occurrence_ids)
                }
            };
            let ids = Arc::new(
                build_table_view(
                    &cache_entry.dataset,
                    &cache_entry.lookups,
                    &rows,
                    &query,
                    filter_tuning
                )
            );
            table_view_cache
                .publish(TableViewEntry {
                    session_key: session.clone(),
                    user_id: user.clone(),
                    raw_load_generation: cache_entry.generation,
                    filtered_fingerprint: source_key,
                    query_fingerprint,
                    row_ids: Arc::clone(&ids),
                    created_at: crate::Application::filtered_cache::now(),
                })
                .map_err(|error| error_response(&error))?;
            ids
        }
    };

    let response = TablePageResponse::new(
        &cache_entry.dataset,
        &cache_entry.lookups,
        source,
        &view,
        query.range
    ).map_err(|error| error_response(&error))?;
    PluginEndpointResponse::json(200, &response)
}

/// The source key of a table view that was built from the source `loaded`; a settings
/// fingerprint is JSON and never equals it.
const LOADED_SOURCE_KEY: &str = "loaded";
