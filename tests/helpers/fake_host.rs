//! Test helper: plays the host of the plugin for the endpoint tests.
//!
//! Only the database function of the host is replaced. It always answers with the payload of
//! `tests/fixtures/snv_payload_one_patient.json` (patient `PATIENT`). All plugin code between the
//! endpoint and this function runs unchanged.
#![allow(dead_code)]

use PluginContracts::{
    ApiContract::{
        PluginCancellation, PluginEndpointError, PluginEndpointRequest, PluginEndpointResponse,
        PluginHostServices, PluginHttpMethod, PluginPrincipal,
    },
    DatabaseContracts::{
        DatabaseColumn, DatabaseError, DatabaseRequest, DatabaseResponse, DatabaseRow,
        DatabaseValue, ResultSet,
    },
    IPlugin::IPlugin,
    PluginAbi::{AbiBuffer, AbiSlice, PluginCancellationV2, PluginHostServicesV2, PLUGIN_STATUS_OK},
};
use uuid::Uuid;

const PAYLOAD: &str = include_str!("../fixtures/snv_payload_one_patient.json");
/// The SQL text of the check of the chosen pairs; the fake database recognises it by this text.
const CHECK_STATEMENT: &str = include_str!("../../sql/snv_selection_check.sql");

/// The patient contained in the fixture payload.
pub const PATIENT: Uuid = Uuid::from_u128(1);

/// The analysis of `PATIENT` in the fixture payload.
pub const ANALYSIS: Uuid = Uuid::from_u128(0xb);

thread_local! {
    /// Payload that the fake database returns on this thread instead of the fixture payload.
    static PAYLOAD_OVERRIDE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Answer of the fake database to the selection check on this thread instead of the default.
    static CHECK_OVERRIDE: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    /// Every request that the plugin sent to the fake database on this thread, oldest first.
    static ALL_DATABASE_REQUESTS: std::cell::RefCell<Vec<DatabaseRequest>> = const { std::cell::RefCell::new(Vec::new()) };
    /// The analysis of each patient in the selections of the payload set by `set_fake_payload`.
    static PAYLOAD_ANALYSES: std::cell::RefCell<std::collections::HashMap<Uuid, Uuid>> = std::cell::RefCell::new(std::collections::HashMap::new());
    /// Last request that the plugin sent to the fake database on this thread.
    static LAST_DATABASE_REQUEST: std::cell::RefCell<Option<DatabaseRequest>> = const { std::cell::RefCell::new(None) };
}

/// The last database request that the plugin sent to the fake host on the calling thread.
pub fn last_database_request() -> Option<DatabaseRequest> {
    LAST_DATABASE_REQUEST.with(|cell| cell.borrow().clone())
}

/// Every database request of the calling thread so far, oldest first (the check, then the load).
pub fn database_requests() -> Vec<DatabaseRequest> {
    ALL_DATABASE_REQUESTS.with(|cell| cell.borrow().clone())
}

/// Makes the fake database answer the selection check of the calling thread with `payload` (the
/// JSON array of verdicts the query would deliver) instead of "every pair is fine".
pub fn set_fake_check(payload: String) {
    CHECK_OVERRIDE.with(|cell| *cell.borrow_mut() = Some(payload));
}

/// The default answer to the selection check: every pair belongs to its patient and has SNV
/// data, computed from the pairs bound as the parameter.
fn all_pairs_fine(request: &DatabaseRequest) -> String {
    let DatabaseRequest::Query(query) = request else { return "[]".to_owned() };
    let Some(DatabaseValue::Text(text)) = query.parameters.first().map(|parameter| parameter.value.clone()) else {
        return "[]".to_owned();
    };
    let pairs: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap_or_default();
    let verdicts: Vec<_> = pairs
        .iter()
        .map(|pair| serde_json::json!({
            "patient_id": pair["patient_id"],
            "analysis_id": pair["analysis_id"],
            "belongs_to_patient": true,
            "has_snv_data": true,
        }))
        .collect();
    serde_json::Value::Array(verdicts).to_string()
}

/// Makes the fake database of the calling thread return `payload` (the JSON text the Molgen
/// query would deliver) instead of the fixture payload.
pub fn set_fake_payload(payload: String) {
    let analyses = serde_json::from_str::<serde_json::Value>(&payload)
        .ok()
        .and_then(|value| value["selections"].as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|pair| {
            let patient = pair["patient_id"].as_str()?.parse().ok()?;
            let analysis = pair["analysis_id"].as_str()?.parse().ok()?;
            Some((patient, analysis))
        })
        .collect();
    PAYLOAD_ANALYSES.with(|cell| *cell.borrow_mut() = analyses);
    PAYLOAD_OVERRIDE.with(|cell| *cell.borrow_mut() = Some(payload));
}

unsafe extern "C" fn log(_level: u8, _message: AbiSlice) {}

unsafe extern "C" fn execute(
    request: AbiSlice,
    _cancellation: PluginCancellationV2,
    response_out: *mut AbiBuffer,
) -> i32 {
    // SAFETY: the plugin passes a slice that stays readable for the duration of this call.
    let request_bytes = unsafe { request.to_vec() }.expect("request bytes are readable");
    let decoded: DatabaseRequest = serde_json::from_slice(&request_bytes).expect("request decodes");
    let is_check = matches!(&decoded, DatabaseRequest::Query(query) if query.statement == CHECK_STATEMENT);
    let text = if is_check {
        CHECK_OVERRIDE.with(|cell| cell.borrow().clone()).unwrap_or_else(|| all_pairs_fine(&decoded))
    } else {
        PAYLOAD_OVERRIDE.with(|cell| cell.borrow().clone()).unwrap_or_else(|| PAYLOAD.to_owned())
    };
    ALL_DATABASE_REQUESTS.with(|cell| cell.borrow_mut().push(decoded.clone()));
    LAST_DATABASE_REQUEST.with(|cell| *cell.borrow_mut() = Some(decoded));
    let row = DatabaseRow {
        columns: vec![DatabaseColumn {
            name: "payload".to_owned(),
            value: DatabaseValue::Text(text),
        }],
    };
    let response: Result<DatabaseResponse, DatabaseError> =
        Ok(DatabaseResponse::Query(ResultSet { rows: vec![row] }));
    let bytes = serde_json::to_vec(&response).expect("test response serializes");
    // SAFETY: the plugin passes a valid pointer to an empty buffer.
    unsafe { *response_out = AbiBuffer::from_vec(bytes) };
    PLUGIN_STATUS_OK
}

unsafe extern "C" fn free(buffer: AbiBuffer) {
    if !buffer.ptr.is_null() {
        // SAFETY: the buffer was created by `AbiBuffer::from_vec` in `execute`.
        drop(unsafe { Vec::from_raw_parts(buffer.ptr, buffer.len, buffer.capacity) });
    }
}

/// The settings file the endpoint tests use: `annotations.patient_specific` is a required entry.
pub const TEST_CONFIG: &str = r#"{"annotations": {"patient_specific": ["zygosity", "t_*", "n_*"]}}"#;

/// A loaded plugin instance whose host database always returns the fixture payload and whose
/// plugin directory holds `TEST_CONFIG`.
pub fn plugin_with_fake_database() -> Box<dyn IPlugin> {
    plugin_with_fake_database_and_config(Some(TEST_CONFIG))
}

/// The same with another content of the settings file (`None`: no file in the plugin directory).
/// The file is read once while the plugin loads, so the directory is removed again afterwards.
pub fn plugin_with_fake_database_and_config(config: Option<&str>) -> Box<dyn IPlugin> {
    plugin_with_host(config, true)
}

/// A loaded plugin with `TEST_CONFIG` whose host offers no database capability.
pub fn plugin_without_database() -> Box<dyn IPlugin> {
    plugin_with_host(Some(TEST_CONFIG), false)
}

fn plugin_with_host(config: Option<&str>, with_database: bool) -> Box<dyn IPlugin> {
    static COUNTER: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let number = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let directory = std::env::temp_dir().join(
        format!("variant_filter_fake_host_{}_{number}", std::process::id())
    );
    std::fs::create_dir_all(&directory).expect("plugin directory");
    let directory_text = directory.to_string_lossy().into_owned();
    let host = PluginHostServicesV2::new(
        log,
        with_database.then_some(execute as _),
        with_database.then_some(free as _),
        AbiSlice::from_bytes(directory_text.as_bytes()),
    );
    let services = PluginHostServices::from_abi(host).expect("host services decode");
    if let Some(text) = config {
        let configuration_directory = services
            .plugin_configuration_directory("VariantFilter")
            .expect("plugin configuration directory");
        std::fs::create_dir_all(&configuration_directory).expect("plugin configuration directory");
        std::fs::write(configuration_directory.join("VariantFilter.config.json"), text).expect("settings file");
    }
    let mut plugin = VariantFilter::CreatePlugin();
    assert!(plugin.on_load_with_host(&services));
    let _ = std::fs::remove_dir_all(&directory);
    plugin
}

pub fn request(
    endpoint_id: &str,
    method: PluginHttpMethod,
    path: &str,
    body: Vec<u8>,
    user_id: &str,
    session_id: &str,
) -> PluginEndpointRequest {
    PluginEndpointRequest {
        request_id: None,
        endpoint_id: endpoint_id.to_owned(),
        method,
        raw_path: path.to_owned(),
        base_path: String::new(),
        raw_query: None,
        content_type: Some("application/json".to_owned()),
        body,
        principal: PluginPrincipal {
            user_id: user_id.to_owned(),
            username: user_id.to_owned(),
            given_name: String::new(),
            family_name: String::new(),
            groups: Vec::new(),
            session_id: session_id.to_owned(),
        },
    }
}

pub fn call(
    plugin: &dyn IPlugin,
    request: PluginEndpointRequest,
) -> Result<PluginEndpointResponse, PluginEndpointError> {
    plugin.handle_endpoint(request, &PluginCancellation::uncancelled())
}

pub fn load(plugin: &dyn IPlugin, user_id: &str, session_id: &str) -> Result<PluginEndpointResponse, PluginEndpointError> {
    load_selections(plugin, user_id, session_id, &[(PATIENT, ANALYSIS)])
}

/// Posts the chosen `(patient_id, analysis_id)` pairs to `/loadSnvData`, as the UI does.
pub fn load_selections(plugin: &dyn IPlugin, user_id: &str, session_id: &str, pairs: &[(Uuid, Uuid)]) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let selections: Vec<_> = pairs
        .iter()
        .map(|(patient_id, analysis_id)| serde_json::json!({ "patient_id": patient_id, "analysis_id": analysis_id }))
        .collect();
    load_body(plugin, user_id, session_id, &serde_json::json!({ "selections": selections }))
}

/// Posts any JSON body to `/loadSnvData`.
pub fn load_body(plugin: &dyn IPlugin, user_id: &str, session_id: &str, body: &serde_json::Value) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let body = serde_json::to_vec(body).expect("body");
    call(plugin, request("load-snv-data", PluginHttpMethod::Post, "/loadSnvData", body, user_id, session_id))
}

pub fn filter(plugin: &dyn IPlugin, user_id: &str, session_id: &str) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let settings = VariantFilter::Domain::SnvFilter::FilterSettings {
        index_uuid: PATIENT,
        ..Default::default()
    };
    let body = serde_json::to_vec(&settings).expect("body");
    call(plugin, request("filter-snv-data", PluginHttpMethod::Post, "/filterSnvData", body, user_id, session_id))
}

/// Loads the given patients, each with its analysis from the selections of the payload set by
/// `set_fake_payload`, else with `ANALYSIS` of the fixture payload.
pub fn load_patients(plugin: &dyn IPlugin, user_id: &str, session_id: &str, patient_ids: &[Uuid]) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let pairs: Vec<(Uuid, Uuid)> = PAYLOAD_ANALYSES.with(|cell| {
        let analyses = cell.borrow();
        patient_ids.iter().map(|patient_id| (*patient_id, analyses.get(patient_id).copied().unwrap_or(ANALYSIS))).collect()
    });
    load_selections(plugin, user_id, session_id, &pairs)
}

/// Posts `settings` (the JSON the UI sends) to `/filterSnvData`.
pub fn filter_with(plugin: &dyn IPlugin, user_id: &str, session_id: &str, settings: &serde_json::Value) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let body = serde_json::to_vec(settings).expect("body");
    call(plugin, request("filter-snv-data", PluginHttpMethod::Post, "/filterSnvData", body, user_id, session_id))
}

/// Calls `GET /getSnvTable` with the given raw query string (as the host passes it on).
pub fn get_table(plugin: &dyn IPlugin, user_id: &str, session_id: &str, raw_query: Option<&str>) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let mut table_request = request("get-snv-table", PluginHttpMethod::Get, "/getSnvTable", Vec::new(), user_id, session_id);
    table_request.raw_query = raw_query.map(str::to_owned);
    call(plugin, table_request)
}

/// Calls `GET /getSnvState` and returns the parsed JSON body.
pub fn get_state(plugin: &dyn IPlugin, user_id: &str, session_id: &str) -> Result<serde_json::Value, PluginEndpointError> {
    let state_request = request("get-snv-state", PluginHttpMethod::Get, "/getSnvState", Vec::new(), user_id, session_id);
    let response = call(plugin, state_request)?;
    assert_eq!(response.status, 200);
    Ok(serde_json::from_slice(&response.body).expect("the state is JSON"))
}

/// Calls `GET /getSnvColumns`.
pub fn get_columns(plugin: &dyn IPlugin, user_id: &str, session_id: &str) -> Result<PluginEndpointResponse, PluginEndpointError> {
    call(plugin, request("get-snv-columns", PluginHttpMethod::Get, "/getSnvColumns", Vec::new(), user_id, session_id))
}

/// Calls `GET /getPatientAnalyses` with the given raw query string (as the host passes it on).
pub fn get_patient_analyses(plugin: &dyn IPlugin, user_id: &str, session_id: &str, raw_query: Option<&str>) -> Result<PluginEndpointResponse, PluginEndpointError> {
    let mut analyses_request = request("get-patient-analyses", PluginHttpMethod::Get, "/getPatientAnalyses", Vec::new(), user_id, session_id);
    analyses_request.raw_query = raw_query.map(str::to_owned);
    call(plugin, analyses_request)
}
