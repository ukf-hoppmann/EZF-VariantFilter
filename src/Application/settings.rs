//! The settings of a plugin instance, merged from three sources.
//!
//! Order per value: environment variable, then the settings file, then the default. A value that
//! is missing, empty (environment), not a positive integer, or `0` is ignored and the next
//! source applies; an ignored non-empty value is reported as a warning. The timers of the
//! sub-caches (`raw`, `filtered`, `table_view`, `state`) also accept the word `session`: the sub-cache then
//! follows the session timer (R-CACHE-6). The file is read through the [`SettingsFileSource`]
//! port, so this module does no I/O. Settings are read once when the host loads the plugin; a
//! change takes effect after a restart.
use crate::Application::{
    cache_policy::{
        CacheTimer,
        DEFAULT_MAX_BYTES,
        DEFAULT_MAX_SESSIONS,
        DEFAULT_SESSION_TTL,
        SessionCachePolicy,
    },
    filter_tuning::{ DEFAULT_BLOCK_SIZE, DEFAULT_THREADS, FilterTuning },
};
use crate::Domain::PatientSpecificNames;
use serde_json::Value;
use std::{ env, fmt, time::Duration };

/// Name of the settings file in the plugin's directory. Plugin-specific because the plugin root
/// is shared by several plugins.
pub const SETTINGS_FILE_NAME: &str = "VariantFilter.config.json";

/// What reading the settings file gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsFileState {
    /// No file (or no plugin directory): not a problem.
    Missing,
    Text(String),
    /// The file exists but could not be read; the reason is for the log.
    Unreadable(String),
}

/// Port: the text of the settings file. Implemented by an adapter.
pub trait SettingsFileSource {
    fn read(&self) -> SettingsFileState;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingSource {
    Default,
    File,
    Environment,
}

impl SettingSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::File => "file",
            Self::Environment => "environment",
        }
    }
}

/// What a setting is set to: a number, or the word `session` for a timer that follows the session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingData {
    Number(u64),
    Session,
}

impl fmt::Display for SettingData {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => write!(formatter, "{number}"),
            Self::Session => formatter.write_str("session"),
        }
    }
}

/// One effective value with the key it has in the file (`section.key`) and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingValue {
    pub key: &'static str,
    pub value: SettingData,
    pub source: SettingSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSettings {
    pub session_cache: SessionCachePolicy,
    pub filter: FilterTuning,
    /// Every setting with its effective value and source, in a fixed order.
    pub values: Vec<SettingValue>,
    pub warnings: Vec<String>,
    /// The annotation names that differ per patient (`annotations.patient_specific`, file only).
    /// The entry is required: if it is missing or cannot be used, the reason is the error and the
    /// plugin answers every endpoint with a configuration error. An empty list is valid and
    /// reported as a warning.
    pub patient_specific: Result<PatientSpecificNames, String>,
    /// Where loads read from (`data_source.mode`); the database unless the demo data are chosen.
    pub data_source: DataSourceKind,
    pub data_source_origin: SettingSource,
}

/// Where a load reads its data from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DataSourceKind {
    /// The database of the host (the normal operation).
    #[default]
    Database,
    /// Made-up demo data that the plugin generates itself; no database is needed. For building
    /// and showing the UI before real data are in the database.
    Demo,
}

impl DataSourceKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Database => "database",
            Self::Demo => "demo",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "database" => Some(Self::Database),
            "demo" => Some(Self::Demo),
            _ => None,
        }
    }
}

/// Section, key, and environment variable of the data source.
pub const DATA_SOURCE_SECTION: &str = "data_source";
pub const DATA_SOURCE_KEY: &str = "mode";
pub const DATA_SOURCE_VARIABLE: &str = "VARIANT_FILTER_DATA_SOURCE";

/// Section and keys of the list of patient-specific annotations in the settings file.
pub const PATIENT_SPECIFIC_SECTION: &str = "annotations";
pub const PATIENT_SPECIFIC_KEY: &str = "patient_specific";
/// A key of the section that the plugin ignores without a warning: the settings file is JSON and
/// has no comments, so the template carries its explanation in this key.
pub const COMMENT_KEY: &str = "_comment";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Number,
    /// A number or the word `session`.
    NumberOrSession,
}

struct Descriptor {
    /// `section.key`, as shown in the log and in warnings.
    name: &'static str,
    section: &'static str,
    key: &'static str,
    variable: &'static str,
    kind: Kind,
    default: SettingData,
}

const DEFAULT_SESSION_MINUTES: u64 = DEFAULT_SESSION_TTL.as_secs() / 60;

const DESCRIPTORS: [Descriptor; 10] = [
    Descriptor {
        name: "filter.block_size",
        section: "filter",
        key: "block_size",
        variable: "VARIANT_FILTER_FILTER_BLOCK_SIZE",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_BLOCK_SIZE as u64),
    },
    Descriptor {
        name: "filter.threads",
        section: "filter",
        key: "threads",
        variable: "VARIANT_FILTER_FILTER_THREADS",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_THREADS as u64),
    },
    Descriptor {
        name: "session.ttl_minutes",
        section: "session",
        key: "ttl_minutes",
        variable: "VARIANT_FILTER_SESSION_TTL_MINUTES",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_SESSION_MINUTES),
    },
    Descriptor {
        name: "session.max_sessions",
        section: "session",
        key: "max_sessions",
        variable: "VARIANT_FILTER_SESSION_MAX_SESSIONS",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_MAX_SESSIONS as u64),
    },
    Descriptor {
        name: "raw.ttl_minutes",
        section: "raw",
        key: "ttl_minutes",
        variable: "VARIANT_FILTER_RAW_TTL_MINUTES",
        kind: Kind::NumberOrSession,
        default: SettingData::Session,
    },
    Descriptor {
        name: "filtered.ttl_minutes",
        section: "filtered",
        key: "ttl_minutes",
        variable: "VARIANT_FILTER_FILTERED_TTL_MINUTES",
        kind: Kind::NumberOrSession,
        default: SettingData::Session,
    },
    Descriptor {
        name: "filtered.max_bytes",
        section: "filtered",
        key: "max_bytes",
        variable: "VARIANT_FILTER_FILTERED_MAX_BYTES",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_MAX_BYTES as u64),
    },
    Descriptor {
        name: "table_view.ttl_minutes",
        section: "table_view",
        key: "ttl_minutes",
        variable: "VARIANT_FILTER_TABLE_VIEW_TTL_MINUTES",
        kind: Kind::NumberOrSession,
        default: SettingData::Session,
    },
    Descriptor {
        name: "state.ttl_minutes",
        section: "state",
        key: "ttl_minutes",
        variable: "VARIANT_FILTER_STATE_TTL_MINUTES",
        kind: Kind::NumberOrSession,
        default: SettingData::Session,
    },
    Descriptor {
        name: "table_view.max_bytes",
        section: "table_view",
        key: "max_bytes",
        variable: "VARIANT_FILTER_TABLE_VIEW_MAX_BYTES",
        kind: Kind::Number,
        default: SettingData::Number(DEFAULT_MAX_BYTES as u64),
    },
];

/// Settings of the former separate caches. They are not read any more; a file or an environment
/// that still has one gets a warning that names the new key.
const FORMER_KEYS: [(&str, &str, &str); 5] = [
    ("snv_cache", "ttl_secs", "session.ttl_minutes"),
    ("snv_cache", "max_sessions", "session.max_sessions"),
    ("filtered_cache", "ttl_secs", "filtered.ttl_minutes"),
    ("filtered_cache", "max_sessions", "session.max_sessions"),
    ("filtered_cache", "max_bytes", "filtered.max_bytes"),
];

const FORMER_VARIABLES: [(&str, &str); 5] = [
    ("VARIANT_FILTER_SNV_CACHE_TTL_SECS", "VARIANT_FILTER_SESSION_TTL_MINUTES"),
    ("VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS", "VARIANT_FILTER_SESSION_MAX_SESSIONS"),
    ("VARIANT_FILTER_FILTERED_CACHE_TTL_SECS", "VARIANT_FILTER_FILTERED_TTL_MINUTES"),
    ("VARIANT_FILTER_FILTERED_CACHE_MAX_SESSIONS", "VARIANT_FILTER_SESSION_MAX_SESSIONS"),
    ("VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES", "VARIANT_FILTER_FILTERED_MAX_BYTES"),
];

/// The sections of the former separate caches.
const FORMER_SECTIONS: [&str; 2] = ["snv_cache", "filtered_cache"];

impl ResolvedSettings {
    /// Environment and defaults only (no file).
    pub fn from_environment() -> Self {
        Self::resolve(&SettingsFileState::Missing, |key| env::var(key).ok())
    }

    /// Environment (read through `env_lookup`), file, and defaults, in this order.
    pub fn resolve(
        file: &SettingsFileState,
        env_lookup: impl Fn(&str) -> Option<String>
    ) -> Self {
        let mut warnings = Vec::new();
        let document = parse_document(file, &mut warnings);
        report_former_variables(&env_lookup, &mut warnings);

        let mut values = Vec::with_capacity(DESCRIPTORS.len());
        for descriptor in &DESCRIPTORS {
            values.push(resolve_value(descriptor, &env_lookup, document.as_ref(), &mut warnings));
        }

        let number = |name: &str, fallback: u64| -> u64 {
            match values.iter().find(|value| value.key == name).map(|value| value.value) {
                Some(SettingData::Number(number)) => number,
                _ => fallback,
            }
        };
        let timer = |name: &str| -> CacheTimer {
            match values.iter().find(|value| value.key == name).map(|value| value.value) {
                Some(SettingData::Number(minutes)) => CacheTimer::Own(minutes_to_duration(minutes)),
                _ => CacheTimer::FollowSession,
            }
        };
        let session_ttl = minutes_to_duration(number("session.ttl_minutes", DEFAULT_SESSION_MINUTES));
        for name in ["raw.ttl_minutes", "filtered.ttl_minutes", "table_view.ttl_minutes", "state.ttl_minutes"] {
            if matches!(timer(name), CacheTimer::Own(own) if own > session_ttl) {
                warnings.push(
                    format!("\"{name}\" is longer than \"session.ttl_minutes\"; the sub-cache is cleared with its session, so the longer value has no effect")
                );
            }
        }
        let session_cache = SessionCachePolicy::new(
            session_ttl,
            to_usize(number("session.max_sessions", DEFAULT_MAX_SESSIONS as u64))
        )
            .with_raw(timer("raw.ttl_minutes"))
            .with_filtered(
                timer("filtered.ttl_minutes"),
                to_usize(number("filtered.max_bytes", DEFAULT_MAX_BYTES as u64))
            )
            .with_table_view(
                timer("table_view.ttl_minutes"),
                to_usize(number("table_view.max_bytes", DEFAULT_MAX_BYTES as u64))
            )
            .with_state(timer("state.ttl_minutes"));
        let filter = FilterTuning {
            block_size: to_usize(number("filter.block_size", DEFAULT_BLOCK_SIZE as u64)),
            threads: to_usize(number("filter.threads", DEFAULT_THREADS as u64)),
        };
        let patient_specific = resolve_patient_specific(document.as_ref(), &mut warnings);
        let (data_source, data_source_origin) = resolve_data_source(&env_lookup, document.as_ref(), &mut warnings);
        Self { session_cache, filter, values, warnings, patient_specific, data_source, data_source_origin }
    }

    /// One line per setting: `section.key = value (source)`; the plugin writes them to its log
    /// when it loads. No patient data.
    pub fn value_lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self.values
            .iter()
            .map(|setting| format!("{} = {} ({})", setting.key, setting.value, setting.source.label()))
            .collect();
        lines.push(
            format!(
                "{DATA_SOURCE_SECTION}.{DATA_SOURCE_KEY} = {} ({})",
                self.data_source.label(),
                self.data_source_origin.label()
            )
        );
        lines
    }
}

impl Default for ResolvedSettings {
    fn default() -> Self {
        Self::from_environment()
    }
}

fn minutes_to_duration(minutes: u64) -> Duration {
    Duration::from_secs(minutes.saturating_mul(60))
}

fn to_usize(value: u64) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
}

fn report_former_variables(
    env_lookup: &impl Fn(&str) -> Option<String>,
    warnings: &mut Vec<String>
) {
    for (former, current) in FORMER_VARIABLES {
        if env_lookup(former).is_some_and(|value| !value.trim().is_empty()) {
            warnings.push(
                format!("the environment variable {former} is no longer read; use {current} (timers are in minutes)")
            );
        }
    }
}

/// The settings file as a JSON object, or `None` when there is none or it cannot be used.
fn parse_document(
    file: &SettingsFileState,
    warnings: &mut Vec<String>
) -> Option<serde_json::Map<String, Value>> {
    let text = match file {
        SettingsFileState::Missing => {
            return None;
        }
        SettingsFileState::Unreadable(reason) => {
            warnings.push(
                format!("the settings file {SETTINGS_FILE_NAME} could not be read ({reason}); it is ignored")
            );
            return None;
        }
        SettingsFileState::Text(text) => text,
    };
    match serde_json::from_str::<Value>(text) {
        Ok(Value::Object(document)) => {
            report_unknown_keys(&document, warnings);
            Some(document)
        }
        Ok(_) => {
            warnings.push(
                format!("the settings file {SETTINGS_FILE_NAME} must contain one JSON object; it is ignored")
            );
            None
        }
        Err(error) => {
            warnings.push(
                format!("the settings file {SETTINGS_FILE_NAME} is not valid JSON ({error}); it is ignored")
            );
            None
        }
    }
}

fn report_unknown_keys(document: &serde_json::Map<String, Value>, warnings: &mut Vec<String>) {
    for (section, content) in document {
        // A comment at the top of the file (the legend of the template).
        if section == COMMENT_KEY {
            continue;
        }
        if FORMER_SECTIONS.contains(&section.as_str()) {
            report_former_section(section, content, warnings);
            continue;
        }
        let mut known_keys: Vec<&str> = DESCRIPTORS.iter()
            .filter(|descriptor| descriptor.section == section)
            .map(|descriptor| descriptor.key)
            .collect();
        if !known_keys.is_empty() {
            // Every section may carry a comment (the settings file is JSON and has none).
            known_keys.push(COMMENT_KEY);
        }
        if section == PATIENT_SPECIFIC_SECTION {
            known_keys = vec![PATIENT_SPECIFIC_KEY, COMMENT_KEY];
        }
        if section == DATA_SOURCE_SECTION {
            known_keys = vec![DATA_SOURCE_KEY, COMMENT_KEY];
        }
        if known_keys.is_empty() {
            warnings.push(format!("unknown key \"{section}\" in the settings file is ignored"));
            continue;
        }
        let Value::Object(entries) = content else {
            warnings.push(format!("\"{section}\" in the settings file must be an object; it is ignored"));
            continue;
        };
        for key in entries.keys().filter(|key| !known_keys.contains(&key.as_str())) {
            warnings.push(format!("unknown key \"{section}.{key}\" in the settings file is ignored"));
        }
    }
}

fn report_former_section(section: &str, content: &Value, warnings: &mut Vec<String>) {
    let Value::Object(entries) = content else {
        warnings.push(format!("\"{section}\" in the settings file must be an object; it is ignored"));
        return;
    };
    for key in entries.keys() {
        let current = FORMER_KEYS
            .iter()
            .find(|(former_section, former_key, _)| *former_section == section && former_key == key)
            .map(|(_, _, current)| *current);
        match current {
            Some(current) => warnings.push(
                format!("\"{section}.{key}\" in the settings file is no longer read; use \"{current}\" (timers are in minutes)")
            ),
            None => warnings.push(format!("unknown key \"{section}.{key}\" in the settings file is ignored")),
        }
    }
}

fn resolve_value(
    descriptor: &Descriptor,
    env_lookup: &impl Fn(&str) -> Option<String>,
    document: Option<&serde_json::Map<String, Value>>,
    warnings: &mut Vec<String>
) -> SettingValue {
    let key = descriptor.name;
    let mut found: Option<(SettingData, SettingSource)> = None;

    if let Some(raw) = env_lookup(descriptor.variable).filter(|raw| !raw.trim().is_empty()) {
        match parse_text(raw.trim(), descriptor.kind) {
            Some(data) => {
                found = Some((data, SettingSource::Environment));
            }
            None => warnings.push(
                format!("the environment variable {} is not {}; it is ignored", descriptor.variable, expected(descriptor.kind))
            ),
        }
    }

    if let Some(entry) = file_entry(document, descriptor) {
        match parse_json(entry, descriptor.kind) {
            Some(data) => {
                if found.is_none() {
                    found = Some((data, SettingSource::File));
                }
            }
            None => warnings.push(
                format!("the value of \"{key}\" in the settings file is not {}; it is ignored", expected(descriptor.kind))
            ),
        }
    }

    let (value, source) = found.unwrap_or((descriptor.default, SettingSource::Default));
    SettingValue { key, value, source }
}

fn expected(kind: Kind) -> &'static str {
    match kind {
        Kind::Number => "a positive integer",
        Kind::NumberOrSession => "a positive integer or the word session",
    }
}

fn parse_text(text: &str, kind: Kind) -> Option<SettingData> {
    if kind == Kind::NumberOrSession && text.eq_ignore_ascii_case("session") {
        return Some(SettingData::Session);
    }
    text.parse::<u64>().ok().filter(|number| *number > 0).map(SettingData::Number)
}

fn parse_json(entry: &Value, kind: Kind) -> Option<SettingData> {
    match entry {
        Value::String(text) if kind == Kind::NumberOrSession => parse_text(text.trim(), kind),
        other => other.as_u64().filter(|number| *number > 0).map(SettingData::Number),
    }
}

fn file_entry<'a>(
    document: Option<&'a serde_json::Map<String, Value>>,
    descriptor: &Descriptor
) -> Option<&'a Value> {
    document?.get(descriptor.section)?.as_object()?.get(descriptor.key)
}

/// Reads `data_source.mode` (`database` or `demo`): environment variable first, then the file,
/// then the database. An unusable value is ignored with a warning.
fn resolve_data_source(
    env_lookup: &impl Fn(&str) -> Option<String>,
    document: Option<&serde_json::Map<String, Value>>,
    warnings: &mut Vec<String>
) -> (DataSourceKind, SettingSource) {
    let name = format!("{DATA_SOURCE_SECTION}.{DATA_SOURCE_KEY}");
    if let Some(raw) = env_lookup(DATA_SOURCE_VARIABLE).filter(|raw| !raw.trim().is_empty()) {
        match DataSourceKind::parse(&raw) {
            Some(kind) => return (kind, SettingSource::Environment),
            None => warnings.push(
                format!("the environment variable {DATA_SOURCE_VARIABLE} is not \"database\" or \"demo\"; it is ignored")
            ),
        }
    }
    let entry = document
        .and_then(|document| document.get(DATA_SOURCE_SECTION))
        .and_then(Value::as_object)
        .and_then(|section| section.get(DATA_SOURCE_KEY));
    if let Some(entry) = entry {
        match entry.as_str().and_then(DataSourceKind::parse) {
            Some(kind) => return (kind, SettingSource::File),
            None => warnings.push(
                format!("the value of \"{name}\" in the settings file is not \"database\" or \"demo\"; it is ignored")
            ),
        }
    }
    (DataSourceKind::Database, SettingSource::Default)
}

/// Reads `annotations.patient_specific`. Only the settings file can set it. A missing or unusable
/// entry is an error (its text names the entry, never a value); an empty list is valid and adds a
/// warning, because then no annotation is kept apart per patient.
fn resolve_patient_specific(
    document: Option<&serde_json::Map<String, Value>>,
    warnings: &mut Vec<String>
) -> Result<PatientSpecificNames, String> {
    let name = format!("{PATIENT_SPECIFIC_SECTION}.{PATIENT_SPECIFIC_KEY}");
    let Some(document) = document else {
        return Err(format!("\"{name}\" is required, but {SETTINGS_FILE_NAME} is missing or cannot be used"));
    };
    let entry = document
        .get(PATIENT_SPECIFIC_SECTION)
        .and_then(Value::as_object)
        .and_then(|section| section.get(PATIENT_SPECIFIC_KEY));
    let Some(entry) = entry else {
        return Err(format!("\"{name}\" is required, but it is missing in {SETTINGS_FILE_NAME}"));
    };
    let Value::Array(items) = entry else {
        return Err(format!("\"{name}\" in {SETTINGS_FILE_NAME} must be a list of annotation names"));
    };
    let mut entries = Vec::with_capacity(items.len());
    for item in items {
        let Value::String(text) = item else {
            return Err(format!("\"{name}\" in {SETTINGS_FILE_NAME} must contain only texts"));
        };
        entries.push(text.clone());
    }
    let names = PatientSpecificNames::new(entries).map_err(|reason| format!("\"{name}\": {reason}"))?;
    if names.is_empty() {
        warnings.push(
            format!("\"{name}\" is empty: no annotation is kept apart per patient, so patient-specific values such as the zygosity are treated as general")
        );
    }
    Ok(names)
}
