# NEW-state-loading-flag — Report a running load in the state

## State

- Goal/Status: Prepared, optional ("if possible without large effort"), not discussed yet. (2026-11-25)
- Next step: Decide how a never-closed ticket is handled, then decide whether to build it with the endpoint or later. (2026-11-25)
- Open:
  - Handling of a ticket that is never ended (limit by age, or report the start time and let the UI decide) (2026-11-25)
  - Whether `loading: false` is sent when nothing runs (2026-11-25)
  - Whether a running load without a loaded entry reports `status: "none"` with `loading: true` (2026-11-25)
- Decided:
  - Nothing yet (2026-11-25)
- References: NEW-session-state (notes, spec)

State confirmed after entry 2026-11-25 — Preparation (d04f25521d6f)

## 2026-11-25 — Preparation

### Discussed

- `SessionState.active_ticket` already holds the running load; `begin_load` sets it and `publish` / `abort_load` clear it. The cache has no read method for it.
- `prune_expired` keeps every session with an active ticket, so a ticket left behind by a lost request would keep the session alive and "loading" for good. R-CONC-5 (cancellation ends with `abort_load`) covers normal cancellation, not a crash.
- Options: give the ticket a start time and stop reporting `loading` after a limit; or report `loading_since` and let the UI decide. A new load replaces a stale ticket anyway (`begin_load` overwrites it).

### Decided

- Nothing.

### Open

- See the head.
