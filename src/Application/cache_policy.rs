//! Resource policy of the session cache (R-CACHE-6).
//!
//! The limits are read from the settings (`Application::settings`) and handed to the cache when
//! the plugin is loaded. Every timer is an **idle timer**: a read or a successful write renews it.
use std::time::Duration;

/// The idle time after which a session without a load in progress is removed.
pub const DEFAULT_SESSION_TTL: Duration = Duration::from_secs(30 * 60);
pub const DEFAULT_MAX_SESSIONS: usize = 16;
/// The memory budget of the filtered results and, separately, of the table views.
pub const DEFAULT_MAX_BYTES: usize = 128 * 1024 * 1024;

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
/// per sub-cache (`raw`, `filtered`, `table_view`, `state`). `filtered` and `table_view` have a byte budget over all sessions each; `raw` has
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
    pub state: CacheTimer,
}

impl SessionCachePolicy {
    /// Every sub-cache follows the session timer; the memory budgets are the defaults.
    pub const fn new(session_ttl: Duration, max_sessions: usize) -> Self {
        Self {
            session_ttl,
            max_sessions,
            raw: CacheTimer::FollowSession,
            filtered: CacheTimer::FollowSession,
            filtered_max_bytes: DEFAULT_MAX_BYTES,
            table_view: CacheTimer::FollowSession,
            table_view_max_bytes: DEFAULT_MAX_BYTES,
            state: CacheTimer::FollowSession,
        }
    }

    pub const fn with_raw(mut self, timer: CacheTimer) -> Self {
        self.raw = timer;
        self
    }

    pub const fn with_filtered(mut self, timer: CacheTimer, max_bytes: usize) -> Self {
        self.filtered = timer;
        self.filtered_max_bytes = max_bytes;
        self
    }

    pub const fn with_state(mut self, timer: CacheTimer) -> Self {
        self.state = timer;
        self
    }

    pub const fn with_table_view(mut self, timer: CacheTimer, max_bytes: usize) -> Self {
        self.table_view = timer;
        self.table_view_max_bytes = max_bytes;
        self
    }
}

impl Default for SessionCachePolicy {
    fn default() -> Self {
        Self::new(DEFAULT_SESSION_TTL, DEFAULT_MAX_SESSIONS)
    }
}
