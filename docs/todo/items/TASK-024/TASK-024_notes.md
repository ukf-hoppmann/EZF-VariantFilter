# TASK-024 — Estimate the size of a cache entry without building JSON

## State

- Goal/Status: Rejected by the owner on 2026-11-18. The size estimate is removed, not made cheaper. (2026-11-18)
- Next step: None; the work continues in `NEW-snv-cache-no-byte-budget`. (2026-11-18)
- Open:
  - None (2026-11-18)
- Decided:
  - No byte budget for the SNV cache while datasets stay at about 10,000 index variants (2026-11-18)
  - `cache_size_bytes` is removed from the load response (2026-11-18)
  - No hard limit on the dataset size; the load logs its variant count and the session count and warns above 10,000 variants (2026-11-18)
- References: Spec TASK-024_spec.md; NEW-snv-cache-no-byte-budget; STORY-002

State confirmed after entry 2026-11-18 — Remove the budget instead of estimating cheaper (705a66353423)

## 2026-11-18 — Remove the budget instead of estimating cheaper

### Discussed

- The size is used for the cache byte budget (R-CONC-4) and for `cache_size_bytes` of the load response (display only).
- Without the budget only TTL and session count bound the cache; a very large dataset (1.3 GB at 50,000 variants) can exhaust memory. With the budget, the least recently used idle session is evicted and its user must reload.
- A memory crash by the operating system (SIGKILL) cannot be logged by the plugin; a log line at load time (variant count, sessions) is the usable trace.
- A per-load limit was considered and not wanted: if it crashes, the owner will notice and rebuild.

### Decided

- Reject this task. The work moves to `NEW-snv-cache-no-byte-budget`.
- Remove `cache_size_bytes` completely; log variant count and sessions, warn above 10,000 variants, enforce nothing.

### Open

- None.
