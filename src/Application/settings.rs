//! The settings of a plugin instance, merged from three sources.
//!
//! Order per value: environment variable, then the settings file, then the default. A value that
//! is missing, empty (environment), not a positive integer, or `0` is ignored and the next
//! source applies; an ignored non-empty value is reported as a warning. The file is read through
//! the [`SettingsFileSource`] port, so this module does no I/O. Settings are read once when the
//! host loads the plugin; a change takes effect after a restart.
use crate::Application::{
    cache::{ DEFAULT_IDLE_TTL as SNV_TTL, DEFAULT_MAX_BYTES as SNV_BYTES, DEFAULT_MAX_SESSIONS as SNV_SESSIONS },
    cache_policy::CachePolicy,
    filter_tuning::{ DEFAULT_BLOCK_SIZE, FilterTuning },
    filtered_cache::{
        DEFAULT_IDLE_TTL as FILTERED_TTL,
        DEFAULT_MAX_BYTES as FILTERED_BYTES,
        DEFAULT_MAX_SESSIONS as FILTERED_SESSIONS,
    },
};
use serde_json::Value;
use std::{ env, time::Duration };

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

/// One effective value with the key it has in the file (`section.key`) and where it came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingValue {
    pub key: &'static str,
    pub value: u64,
    pub source: SettingSource,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSettings {
    pub snv_cache: CachePolicy,
    pub filtered_cache: CachePolicy,
    pub filter: FilterTuning,
    /// Every setting with its effective value and source, in a fixed order.
    pub values: Vec<SettingValue>,
    pub warnings: Vec<String>,
}

struct Descriptor {
    /// `section.key`, as shown in the log and in warnings.
    name: &'static str,
    section: &'static str,
    key: &'static str,
    variable: &'static str,
    default: u64,
}

const DESCRIPTORS: [Descriptor; 7] = [
    Descriptor {
        name: "filter.block_size",
        section: "filter",
        key: "block_size",
        variable: "VARIANT_FILTER_FILTER_BLOCK_SIZE",
        default: DEFAULT_BLOCK_SIZE as u64,
    },
    Descriptor {
        name: "snv_cache.ttl_secs",
        section: "snv_cache",
        key: "ttl_secs",
        variable: "VARIANT_FILTER_SNV_CACHE_TTL_SECS",
        default: SNV_TTL.as_secs(),
    },
    Descriptor {
        name: "snv_cache.max_sessions",
        section: "snv_cache",
        key: "max_sessions",
        variable: "VARIANT_FILTER_SNV_CACHE_MAX_SESSIONS",
        default: SNV_SESSIONS as u64,
    },
    Descriptor {
        name: "snv_cache.max_bytes",
        section: "snv_cache",
        key: "max_bytes",
        variable: "VARIANT_FILTER_SNV_CACHE_MAX_BYTES",
        default: SNV_BYTES as u64,
    },
    Descriptor {
        name: "filtered_cache.ttl_secs",
        section: "filtered_cache",
        key: "ttl_secs",
        variable: "VARIANT_FILTER_FILTERED_CACHE_TTL_SECS",
        default: FILTERED_TTL.as_secs(),
    },
    Descriptor {
        name: "filtered_cache.max_sessions",
        section: "filtered_cache",
        key: "max_sessions",
        variable: "VARIANT_FILTER_FILTERED_CACHE_MAX_SESSIONS",
        default: FILTERED_SESSIONS as u64,
    },
    Descriptor {
        name: "filtered_cache.max_bytes",
        section: "filtered_cache",
        key: "max_bytes",
        variable: "VARIANT_FILTER_FILTERED_CACHE_MAX_BYTES",
        default: FILTERED_BYTES as u64,
    },
];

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

        let mut values = Vec::with_capacity(DESCRIPTORS.len());
        for descriptor in &DESCRIPTORS {
            values.push(resolve_value(descriptor, &env_lookup, document.as_ref(), &mut warnings));
        }

        let value = |index: usize| values[index].value;
        let snv_cache = cache_policy(value(1), value(2), value(3));
        let filtered_cache = cache_policy(value(4), value(5), value(6));
        let filter = FilterTuning { block_size: to_usize(value(0)) };
        Self { snv_cache, filtered_cache, filter, values, warnings }
    }

    /// The lines the plugin writes to its log when it loads: every effective value with its
    /// source, then the warnings. No patient data.
    pub fn log_lines(&self) -> Vec<String> {
        let mut lines = self.value_lines();
        lines.extend(self.warnings.iter().map(|warning| format!("warning: {warning}")));
        lines
    }

    /// One line per setting: `section.key = value (source)`.
    pub fn value_lines(&self) -> Vec<String> {
        self.values
            .iter()
            .map(|setting| format!("{} = {} ({})", setting.key, setting.value, setting.source.label()))
            .collect()
    }
}

impl Default for ResolvedSettings {
    fn default() -> Self {
        Self::from_environment()
    }
}

fn cache_policy(ttl_secs: u64, max_sessions: u64, max_bytes: u64) -> CachePolicy {
    CachePolicy::new(Duration::from_secs(ttl_secs), to_usize(max_sessions), to_usize(max_bytes))
}

fn to_usize(value: u64) -> usize {
    usize::try_from(value).unwrap_or(usize::MAX)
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
        let known_keys: Vec<&str> = DESCRIPTORS.iter()
            .filter(|descriptor| descriptor.section == section)
            .map(|descriptor| descriptor.key)
            .collect();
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

fn resolve_value(
    descriptor: &Descriptor,
    env_lookup: &impl Fn(&str) -> Option<String>,
    document: Option<&serde_json::Map<String, Value>>,
    warnings: &mut Vec<String>
) -> SettingValue {
    let key = descriptor.name;
    let mut found: Option<(u64, SettingSource)> = None;

    if let Some(raw) = env_lookup(descriptor.variable).filter(|raw| !raw.trim().is_empty()) {
        match raw.trim().parse::<u64>().ok().filter(|number| *number > 0) {
            Some(number) => {
                found = Some((number, SettingSource::Environment));
            }
            None => warnings.push(
                format!("the environment variable {} is not a positive integer; it is ignored", descriptor.variable)
            ),
        }
    }

    if let Some(entry) = file_entry(document, descriptor) {
        match entry.as_u64().filter(|number| *number > 0) {
            Some(number) => {
                if found.is_none() {
                    found = Some((number, SettingSource::File));
                }
            }
            None => warnings.push(
                format!("the value of \"{key}\" in the settings file is not a positive integer; it is ignored")
            ),
        }
    }

    let (value, source) = found.unwrap_or((descriptor.default, SettingSource::Default));
    SettingValue { key, value, source }
}

fn file_entry<'a>(
    document: Option<&'a serde_json::Map<String, Value>>,
    descriptor: &Descriptor
) -> Option<&'a Value> {
    document?.get(descriptor.section)?.as_object()?.get(descriptor.key)
}
