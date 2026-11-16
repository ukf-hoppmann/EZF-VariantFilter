//! The shared error enum of the plugin (R-ERR-1).
//!
//! Every failure of the plugin is named by one entry of [`VariantFilterError`]. The code that
//! detects a failure chooses the entry and passes it up unchanged; only `Api` knows the HTTP
//! status, the error code, and the user message of an entry. Entries are grouped by what the
//! caller receives (R-ERR-4): two failures get separate entries only if the caller needs a
//! different status or a different message, otherwise the difference goes into `detail`.
//!
//! `detail` is diagnostic text. It never contains patient or variant data, tokens, or a
//! `session_id` (R-SEC-2).

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VariantFilterError {
    /// The cached data of the session, or a load for it, belongs to another user than the
    /// authenticated one. A client error, answered the same way at every endpoint.
    OwnerMismatch {
        detail: String,
    },
    /// A cache (SNV cache or filtered-result cache) cannot take the entry now: all sessions are
    /// active, the memory budget is exhausted, or the entry alone exceeds the budget. `detail`
    /// names the cache and the reason.
    CacheCapacity {
        detail: String,
    },
    /// The SNV cache failed internally: its lock is poisoned, an entry size could not be
    /// estimated, or an entry could not be serialized for the response.
    SnvCacheFailed {
        detail: String,
    },
    /// The filtered-result cache failed internally: its lock is poisoned or an entry size could
    /// not be estimated.
    FilteredCacheFailed {
        detail: String,
    },
    /// A load attempt failed internally: its load ticket is unknown or was replaced by a newer
    /// attempt, the database or query failed, the payload is unreadable, or the data model is
    /// inconsistent. `detail` names the cause.
    LoadFailed {
        detail: String,
    },
    /// The session has no cached SNV data. Applies when reading or filtering before a load.
    SnvCacheNotFound {
        detail: String,
    },
    /// The load request cannot be read: the body is not valid JSON of the expected shape.
    InvalidLoadRequest {
        detail: String,
    },
    /// The load request names no patient.
    MissingPatientIds {
        detail: String,
    },
    /// The load request names the same patient more than once.
    DuplicatePatientIds {
        detail: String,
    },
}

impl VariantFilterError {
    /// The diagnostic text of the entry.
    pub fn detail(&self) -> &str {
        match self {
            Self::OwnerMismatch { detail }
            | Self::CacheCapacity { detail }
            | Self::SnvCacheFailed { detail }
            | Self::FilteredCacheFailed { detail }
            | Self::LoadFailed { detail }
            | Self::SnvCacheNotFound { detail }
            | Self::InvalidLoadRequest { detail }
            | Self::MissingPatientIds { detail }
            | Self::DuplicatePatientIds { detail } => detail,
        }
    }

    fn name(&self) -> &'static str {
        match self {
            Self::OwnerMismatch { .. } => "owner mismatch",
            Self::CacheCapacity { .. } => "cache capacity exhausted",
            Self::SnvCacheFailed { .. } => "SNV cache failed",
            Self::FilteredCacheFailed { .. } => "filtered result cache failed",
            Self::LoadFailed { .. } => "load failed",
            Self::SnvCacheNotFound { .. } => "SNV cache not found",
            Self::InvalidLoadRequest { .. } => "invalid load request",
            Self::MissingPatientIds { .. } => "missing patient IDs",
            Self::DuplicatePatientIds { .. } => "duplicate patient IDs",
        }
    }
}

impl fmt::Display for VariantFilterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.name(), self.detail())
    }
}

impl std::error::Error for VariantFilterError {}
