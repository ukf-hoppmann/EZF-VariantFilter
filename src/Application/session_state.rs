//! The state of a session as the state endpoint reports it (`GET /getSnvState`): built from one
//! snapshot of the session cache. It reads facts only; the dataset is touched for two counts and
//! never copied (R-CACHE-1).
use crate::{
    Application::state_cache::SessionSnapshot,
    Domain::SnvLoad::{ AppliedFilterState, SnvStateResponse },
};

/// Nothing loaded (or the data expired) is `none`; so is a dataset whose `state` is gone.
pub fn build_state_response(snapshot: SessionSnapshot) -> SnvStateResponse {
    let loading = snapshot.loading;
    let Some(loaded) = snapshot.loaded else {
        return SnvStateResponse::None { loading };
    };
    let (raw, state) = (loaded.raw, loaded.state);
    SnvStateResponse::Loaded {
        loading,
        load_id: raw.load_id,
        generation: raw.generation,
        patients: state.facts.patients,
        variant_count: raw.dataset.raw_data.variants.len(),
        annotation_names: raw.lookups.annotation_names().iter().cloned().collect(),
        loaded_at: raw.created_at.and_utc(),
        warnings: state.facts.warnings,
        filter: state.filter.map(|applied| AppliedFilterState {
            settings: applied.settings,
            kept_variant_count: applied.kept_variant_count,
            applied_at: applied.applied_at.and_utc(),
        }),
    }
}
