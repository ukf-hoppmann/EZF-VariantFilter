# NEW-snv-availability — Check whether patients have SNV data (`POST /checkSnvAvailability`)

## State

- Goal/Status: Prepared from the UI request; code checked, not discussed yet. (2026-11-25)
- Next step: Decide the meaning of `has_snv_data`, the list limit, and the error for a database failure. (2026-11-25)
- Open:
  - `has_snv_data` = "at least one analysis" (recommended, same rule as the load) or "at least one SNV" (2026-11-25)
  - Maximum list size (the UI sends up to about 20) (2026-11-25)
  - Error for a failed database read: reuse `LoadFailed` (message says "could not be loaded") or a new entry with its own message (R-ERR-4) (2026-11-25)
  - Endpoint name (2026-11-25)
- Decided:
  - Read only, no cache changed (2026-11-25)
  - Until the backend delivers, the UI loads without the check (2026-11-25)
- References: Spec NEW-snv-availability_spec.md; `/loadSnvData` in `docs/development/interfaces/snv-load.md`

State confirmed after entry 2026-11-25 — Request from the UI and code check (5d0912405caa)

## 2026-11-25 — Request from the UI and code check

### Discussed

- UI request: show per search hit and per chip whether SNV data exist, so patients without data are not loaded; today a patient without analysis aborts the whole load (`not_loaded`, `NO_ANALYSIS_FOUND`).
- Code check: the load picks the first analysis per patient through `samples → sequences → seq_ana_maps → analyses` (`sql/snv_loaded.sql`); the same join gives `analysis_count`. The load reads through a port (`SnvLoadSource`) implemented in `Adapters/Reading/Molgen.rs`; the check needs a second read-only port and a SQL asset (R-API-4: bound parameters, SQL only from `sql/`). Validation (empty, duplicates) exists in `validate_request`.
- Meaning of `has_snv_data`: "an analysis exists" matches exactly what makes the load abort and is cheap. "At least one SNV row" is more literal but needs a count over the variant tables per patient; an analysis with zero SNVs would then differ from the load's behaviour. Recommendation: analysis exists; name it clearly in the docs.
- `analysis_count` greater than 1 means the load will pick `analyses[0]` (see `TASK-007`).
- The current load does not check which patients a user may see (`_user_id` is unused in `MolgenSnvSource`); the check inherits that. Worth a sentence in the docs.
- Error entry: a failed read maps to `LoadFailed` with the user message "The SNV data could not be loaded"; for this call the message is wrong, so R-ERR-4 may justify a separate entry.

### Decided

- Nothing beyond the head.

### Open

- See the head.
