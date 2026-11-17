# NEW-filter-setup-cache — Build the filter lookup data once per dataset

## State

- Goal/Status: Not started. The dependency was moved from the projection task to `NEW-filter-result-ids`, because the cached lookup data (above all the occurrence-to-annotation index) now serves the response of the filtered result as well. (2026-11-17)
- Next step: Plan after `NEW-snv-cache-shared-dataset` and `NEW-filter-result-ids`. (2026-11-17)
- Open:
  - None (2026-11-17)
- Decided:
  - The lookup data belongs to the SNV cache entry of the dataset (R-CACHE-4), built on the first filter request and counted in the byte budget (2026-11-17)
  - Dependency changed to `NEW-filter-result-ids`; the projection is already done (2026-11-17)
- References: Spec NEW-filter-setup-cache_spec.md; STORY-002 notes (2026-11-17); NEW-filter-result-ids; NEW-snv-cache-shared-dataset

State confirmed after entry 2026-11-17 — Dependency and place of the data (97581b16fd0e)

## 2026-11-17 — Dependency and place of the data

### Discussed

- The owner decided that one main cache holds all data and a filter result is only a list of ids (`STORY-002` notes). The index from an occurrence to its annotations is needed by the annotation projection of a filter run and by the response built from the ids; it is built once per dataset and lives in the SNV cache entry (R-CACHE-4).
- `NEW-filter-result-ids` starts with one pass over the annotation map and does not need the index; this task adds it afterwards, so it depends on that task.

### Decided

- The owner approved changing the dependency from `NEW-filter-projection` to `NEW-filter-result-ids`.

### Open

- None.
