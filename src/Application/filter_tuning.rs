//! Tuning of the filter engine (how it works through the variants, not what it filters).
//!
//! Like the cache limits (`cache_policy`), the settings are environment variables of the
//! backend process, read once when a plugin instance is created. A missing, empty,
//! non-numeric, or `0` value is ignored and the default applies.
use std::env;

/// Environment variable of the block size.
pub const BLOCK_SIZE_VARIABLE: &str = "VARIANT_FILTER_FILTER_BLOCK_SIZE";

/// Environment variable of the thread count of the per-variant pass.
pub const THREADS_VARIABLE: &str = "VARIANT_FILTER_FILTER_THREADS";

/// Default thread count: 1 = the per-variant pass runs on the calling thread only.
pub const DEFAULT_THREADS: usize = 1;

/// Default number of candidates a block holds.
pub const DEFAULT_BLOCK_SIZE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FilterTuning {
    /// Number of candidates processed in one go by the per-variant pass of the filter engine.
    /// The result of a filter request does not depend on it.
    pub block_size: usize,
    /// Number of threads the per-variant pass may use (the calling thread included). `1` keeps
    /// the pass on the calling thread. The result of a filter request does not depend on it.
    pub threads: usize,
}

impl FilterTuning {
    pub const DEFAULT: Self = Self { block_size: DEFAULT_BLOCK_SIZE, threads: DEFAULT_THREADS };

    /// Reads the settings from the environment of the process.
    pub fn from_env() -> Self {
        Self::from_lookup(|key| env::var(key).ok())
    }

    /// Reads the settings through `lookup`, which returns the value of a variable name.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Self {
        let positive = |name: &str, default: usize| {
            lookup(name)
                .and_then(|value| value.trim().parse::<usize>().ok())
                .filter(|value| *value > 0)
                .unwrap_or(default)
        };
        Self {
            block_size: positive(BLOCK_SIZE_VARIABLE, Self::DEFAULT.block_size),
            threads: positive(THREADS_VARIABLE, Self::DEFAULT.threads),
        }
    }
}

/// Like the cache defaults, `default()` reads the environment, so a plugin instance created
/// with `Default` picks the settings up. Use [`FilterTuning::DEFAULT`] for the fixed defaults.
impl Default for FilterTuning {
    fn default() -> Self {
        Self::from_env()
    }
}
