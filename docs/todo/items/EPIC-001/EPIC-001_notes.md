# EPIC-001 — SNV-Varianten laden, cachen und filtern

## State

- Goal/Status: `STORY-001`, `STORY-002`, `STORY-006` completed; `STORY-003` and `STORY-004` are open and now required for the epic (2026-11-19).
- Next step: Work `STORY-003`, `STORY-004`, and `NEW-gene-list-validation`; then check the epic's own completion criteria, including the full verification (2026-11-19).
- Open: None.
- Decided:
  - `STORY-003` and `STORY-004` are required for the epic (2026-11-19)
- References: STORY-003, STORY-004, NEW-gene-list-validation

State confirmed after entry 2026-11-19 — Task for the gene list check (04c6ec202462)


## 2026-11-19 — STORY-003 and STORY-004 become required

### Discussed
Both stories had `Required for parent: No`, so the epic could have been closed without them. After `STORY-002` was completed the owner decided otherwise.

### Decided
`Required for parent` is `Yes` for `STORY-003` (stringent gene MOI check) and `STORY-004` (several callers per analysis). The epic stays `In progress` until both are closed.

### Open
None.

## 2026-11-19 — Task for the gene list check

### Decided
The open point "validate the storage form of gene names" (from `STORY-002`) becomes the task `NEW-gene-list-validation` under this epic, required for the epic.
