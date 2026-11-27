//! Per-instance cache resource policy for the in-process VariantFilter caches.
//!
//! The limits are intentionally configuration-by-environment rather than hard-coded in the
//! cache implementations so production deployments can tune them without rebuilding the plugin.
//! TTL is an **idle TTL**: reads and successful writes refresh the last-access timestamp.
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CachePolicy {
    pub idle_ttl: Duration,
    pub max_sessions: usize,
    pub max_bytes: usize,
}

impl CachePolicy {
    pub const fn new(idle_ttl: Duration, max_sessions: usize, max_bytes: usize) -> Self {
        Self { idle_ttl, max_sessions, max_bytes }
    }

    pub fn from_env(prefix: &str, defaults: Self) -> Self {
        let idle_ttl = Duration::from_secs(
            read_u64(prefix, "TTL_SECS", defaults.idle_ttl.as_secs())
        );
        let max_sessions = read_usize(prefix, "MAX_SESSIONS", defaults.max_sessions);
        let max_bytes = read_usize(prefix, "MAX_BYTES", defaults.max_bytes);

        Self {
            idle_ttl,
            max_sessions: max_sessions.max(1),
            max_bytes: max_bytes.max(1),
        }
    }
}

/// Resource policy of the SNV cache: idle TTL and number of sessions. It has no byte budget
/// (R-CONC-4): datasets are agreed to stay at about 10,000 index variants.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnvCachePolicy {
    pub idle_ttl: Duration,
    pub max_sessions: usize,
}

impl SnvCachePolicy {
    pub const fn new(idle_ttl: Duration, max_sessions: usize) -> Self {
        Self { idle_ttl, max_sessions }
    }

    pub fn from_env(prefix: &str, defaults: Self) -> Self {
        let idle_ttl = Duration::from_secs(
            read_u64(prefix, "TTL_SECS", defaults.idle_ttl.as_secs())
        );
        let max_sessions = read_usize(prefix, "MAX_SESSIONS", defaults.max_sessions);
        Self { idle_ttl, max_sessions: max_sessions.max(1) }
    }
}

/// How long one sub-cache of the session cache lives without being read or written (R-CACHE-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheTimer {
    /// The sub-cache has no timer of its own: it lives as long as the session entry (`session`
    /// in the settings).
    FollowSession,
    /// The sub-cache is cleared on its own after this idle time.
    Own(Duration),
}

/// Resource policy of the session cache: the session timer, the number of sessions, and a timer
/// per sub-cache. `filtered` and `table_view` have a byte budget over all sessions each; `raw` has
/// none (R-CONC-4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SessionCachePolicy {
    pub session_ttl: Duration,
    pub max_sessions: usize,
    pub raw: CacheTimer,
    pub filtered: CacheTimer,
    pub filtered_max_bytes: usize,
    pub table_view: CacheTimer,
    pub table_view_max_bytes: usize,
}

impl SessionCachePolicy {
    /// Every sub-cache follows the session timer.
    pub const fn new(session_ttl: Duration, max_sessions: usize) -> Self {
        Self {
            session_ttl,
            max_sessions,
            raw: CacheTimer::FollowSession,
            filtered: CacheTimer::FollowSession,
            filtered_max_bytes: crate::Application::filtered_cache::DEFAULT_MAX_BYTES,
            table_view: CacheTimer::FollowSession,
            table_view_max_bytes: crate::Application::table_view_cache::DEFAULT_MAX_BYTES,
        }
    }

    pub const fn with_table_view(mut self, timer: CacheTimer, max_bytes: usize) -> Self {
        self.table_view = timer;
        self.table_view_max_bytes = max_bytes;
        self
    }

    pub const fn with_filtered(mut self, timer: CacheTimer, max_bytes: usize) -> Self {
        self.filtered = timer;
        self.filtered_max_bytes = max_bytes;
        self
    }

    pub const fn with_raw(mut self, timer: CacheTimer) -> Self {
        self.raw = timer;
        self
    }
}

fn read_u64(prefix: &str, key: &str, default: u64) -> u64 {
    read_string(prefix, key)
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn read_usize(prefix: &str, key: &str, default: usize) -> usize {
    read_string(prefix, key)
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|value| *value > 0)
        .unwrap_or(default)
}

fn read_string(prefix: &str, key: &str) -> Option<String> {
    std::env
        ::var(format!("{prefix}_{key}"))
        .ok()
        .filter(|value| !value.trim().is_empty())
}
