# TASK-022 — Build the filter lookup data once per dataset

## State

- Goal/Status: Not started. The scope is widened to every structure a request rebuilds today (spec section "Structures a request rebuilds today"), including the validation scan that `TASK-030` covered. (2026-11-18)
- Next step: Plan after `TASK-028` and `TASK-029`. (2026-11-18)
- Open:
  - Which derived facts the UI wants per surviving occurrence: decided to be a later task, created by the owner when the UI is built (2026-11-18)
- Decided:
  - The lookup data belongs to the SNV cache entry of the dataset (R-CACHE-4), built on the first filter request and counted in the byte budget (2026-11-17)
  - Dependency changed to `TASK-029`; the projection is already done (2026-11-17)
  - No separate test for the lookup role of the filtered-result cache: `TASK-029` already compares the response built from the ids with the trimmed copy as oracle; it must keep passing (owner, 2026-11-18)
  - The UI fields are not chosen now; the cached lookups stay general by occurrence id, so a field can be added with little effort (owner, 2026-11-18)
  - Spec: reference to `TASK-027` corrected to `TASK-029`; sections on the lookup role and on extensibility added (2026-11-18)
  - Scope widened to the full list of rebuilt structures; `TASK-030` is folded in and is to be closed together with this task (owner decision, 2026-11-18)
- References: Spec TASK-022_spec.md; TASK-030; STORY-002 notes (2026-11-17); TASK-029; TASK-028

State confirmed after entry 2026-11-18 — Open questions answered, spec corrected (8458cefa0b2b)

## 2026-11-17 — Dependency and place of the data

### Discussed

- The owner decided that one main cache holds all data and a filter result is only a list of ids (`STORY-002` notes). The index from an occurrence to its annotations is needed by the annotation projection of a filter run and by the response built from the ids; it is built once per dataset and lives in the SNV cache entry (R-CACHE-4).
- `TASK-029` starts with one pass over the annotation map and does not need the index; this task adds it afterwards, so it depends on that task.

### Decided

- The owner approved changing the dependency from `TASK-027` to `TASK-029`.

### Open

- None.

## 2026-11-18 — Scope widened, TASK-030 folded in

### Discussed

- Review of the claim that R-CACHE-4 is provisional until this task is done. Checked against the code: the variant-to-simple-variant map is built twice per request, the variant map is passed three times, the annotation map is passed twice (projection and response), and the validation scan copies every annotation name. The spec named only the occurrence-to-annotation index and the distinct names, so the list was incomplete.
- `TASK-030` covers the validation scan and depends on the distinct names of this task; the two touch the same code.

### Decided

- Owner: extend this task. Completion criteria 5 to 7 added (every rebuilt structure cached with the dataset, a second request builds none of them, R-CACHE-4 loses its provisional marker). Spec section "Structures a request rebuilds today" added.
- `TASK-030` is folded in (owner's decision); it is to be closed together with this task. Its dependencies are not changed.

### Open

- The test for the lookup role of the filtered-result cache (response built from the cached ids alone) is not yet assigned to a task.

## 2026-11-18 — Open questions answered, spec corrected

### Discussed

- Lookup role of the filtered-result cache: do the ids allow a complete, fully annotated set of the survivors? Yes, by `TASK-029`: the dataset in the SNV cache holds all records and the response is read by id. Its oracle test already checks this against the trimmed copy.
- UI fields: not known yet.

### Decided

- Owner: no extra test here; `TASK-029`'s test covers it. The UI fields become a later task when the UI is built; the lookups stay general so a field is cheap to add.
- Spec corrected (`TASK-027` to `TASK-029`, criterion 7 mentioned, two new sections).

### Open

- None.
