# NEW-session-state — Report the current SNV state of a session (`GET /getSnvState`)

## State

- Goal/Status: Prepared from the UI request; code checked, nothing implemented. To be discussed item by item. (2026-11-25)
- Next step: Discuss `NEW-state-cache-facts` (where the applied settings live, R-CACHE-1), then the endpoint name and shape. (2026-11-25)
- Open:
  - Final endpoint name (`/getSnvState` is the UI's proposal) (2026-11-25)
  - `status: "none"`: omit the other fields or send them as `null` (2026-11-25)
  - Whether the filter dropping out after 10 idle minutes (filtered cache TTL) while the data stays loaded (30 minutes) is acceptable for the UI (2026-11-25)
  - Whether `loading` is built now or later, see `NEW-state-loading-flag` (2026-11-25)
- Decided:
  - The backend is prepared only; the owner discusses each item before implementation (2026-11-25)
  - The UI builds against a mockup first; the backend follows (2026-11-25)
  - No new entry of the shared error enum: an owner mismatch reuses `OwnerMismatch` (403 `variant_filter_owner_mismatch`) (2026-11-25)
- References: Spec NEW-session-state_spec.md; NEW-state-cache-facts, NEW-state-loading-flag, NEW-state-endpoint

State confirmed after entry 2026-11-25 — Request from the UI and code check (632f2ffca318)

## 2026-11-25 — Request from the UI and code check

### Discussed

- The UI (its story `STORY-026`, filter mask `STORY-025`; these are UI backlog ids, not ids of this backlog) asks the backend after a page reload and whenever a tab comes to the front: what is loaded, which filter applies. Business state lives only in the backend (UI rule 4).
- Code check. Present: the SNV cache entry holds `load_id`, `generation`, `patient_ids`, `created_at`, the dataset, and the lookups; variant count and annotation names are derivable. Missing: the analysis id per patient and the warnings are only returned once in the `/loadSnvData` response. The filtered result entry holds only the settings fingerprint (a serialized JSON string, a cache key, not a contract).
- Options for the applied settings: (a) settings in the filtered result entry: simple, the generation check resets them on a new load, a failed run publishes nothing; needs a wording change of R-CACHE-1, which lists what that entry holds. (b) settings in the SNV entry: rejected, the entry is immutable once published (R-CACHE-4) while the filter changes later. (c) parse the fingerprint back: rejected, it is a key and not a stable contract.
- Recommendation: (a), and accept that the filter is reported as `null` after the filtered result expired: `/getSnvTable` would answer 404 then anyway.
- `loading` is cheap in principle: the session already holds the active load ticket. Risk: a ticket that is never closed keeps the session "loading" forever, because sessions with an active ticket are not pruned.
- One detail of `filter_snv_data`: the result is published before the response is built; if building fails, the applied filter has changed although the call failed. Small, but the state would show it.

### Decided

- Items created as stories and tasks; discussion before implementation.

### Open

- All points under Open in the head.
