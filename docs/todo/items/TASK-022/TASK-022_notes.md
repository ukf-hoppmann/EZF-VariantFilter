# TASK-022 — Build the filter lookup data once per dataset

## State

- Goal/Status: In progress (plan being approved). The scope is widened to every structure a request rebuilds today (spec section "Structures a request rebuilds today"), including the validation scan that `TASK-030` covered. (2026-11-18)
- Next step: Owner approves the plan; then implement in sections; measure the build time at load with the benchmark. (2026-11-18)
- Open:
  - Plan awaits the owner's approval (own type `SnvLookups` next to the dataset in the entry, id-based, see entry 2026-11-18 "Place of the lookups") (2026-11-18)
  - Build time at load on generated data, to be measured before the plan (2026-11-18)
  - Which derived facts the UI wants per surviving occurrence: decided to be a later task, created by the owner when the UI is built (2026-11-18)
- Decided:
  - The lookup data belongs to the SNV cache entry of the dataset (R-CACHE-4), built when the dataset is loaded (before `publish`, no lock) and counted in the byte budget; replaces the earlier "first filter request" design (owner, 2026-11-18)
  - Dependency changed to `TASK-029`; the projection is already done (2026-11-17)
  - No separate test for the lookup role of the filtered-result cache: `TASK-029` already compares the response built from the ids with the trimmed copy as oracle; it must keep passing (owner, 2026-11-18)
  - The UI fields are not chosen now; the cached lookups stay general by occurrence id, so a field can be added with little effort (owner, 2026-11-18)
  - R-CACHE-4 extended: build at entry creation, immutable entry, new lookup data only in the build step (2026-11-18)
  - Spec: reference to `TASK-027` corrected to `TASK-029`; sections on the lookup role and on extensibility added (2026-11-18)
  - Scope widened to the full list of rebuilt structures; `TASK-030` is folded in and is to be closed together with this task (owner decision, 2026-11-18)
- References: Spec TASK-022_spec.md; TASK-030; STORY-002 notes (2026-11-17); TASK-029; TASK-028

State confirmed after entry 2026-11-18 — Place of the lookups (code check) (06b370054622)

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

## 2026-11-18 — Build at load instead of on the first request

### Discussed

- Question (owner): why not build the structures when the data is loaded, so that the entry holds the complete name space of the loaded data?
- Option A, first filter request: the load stays fast and unfiltered datasets cost nothing; but an entry that changes after publication, a "not built yet" state, and a build race between concurrent first requests (R-CONC-2).
- Option B, at load: the entry is complete and immutable after `publish`, no race, the first filter request is as fast as every other one, the byte budget knows the full size at publication; but the load is longer and datasets that are never filtered pay memory and time.
- Code check: the load runs `begin_load`, `source.load`, `normalize_snv_payload`, then `publish_loaded` (dataset, footprint, distinct annotation names) outside the lock, then `cache.publish` under a short lock. The build fits in `publish_loaded` before `publish`. The distinct annotation names are already computed there for the load response and then dropped.
- Recommendation: option B.

### Decided

- Owner: build at load; a longer load is acceptable ("it is built either way").
- R-CACHE-4 is extended with the build time, the immutable entry, and the rule that new lookup data is added to the build step. Spec and completion criteria 1, 3, 4, 6 adjusted.

### Open

- Place of the lookups (in the dataset type or next to it in the entry) depends on the layer rules; to be checked for the plan.
- Build time at load on generated data (50,000 index variants) to be measured first.

## 2026-11-18 — Place of the lookups (code check)

### Discussed

- Layer rules: `Application` may import `Domain`, and `Domain` holds data types and the rules that create them. The dataset already carries one derived index (`VariantMap`, serialized with the dataset and rebuildable from the raw data).
- Code check: the structures a request builds today (`PreparedDataset`, `ParentIndex`, `AnnotationProjection`, `SurvivorsView`) borrow from the dataset (`&'a SimpleVariantRecord`, `SnvKey<'a>`). Such borrows cannot be stored next to the dataset in the same cache entry (self-referencing). The cached lookups must hold ids and owned keys, not references.
- Option A: add the lookups as fields of `SnvDataset`. They would be part of its serialization (`serialized_footprint`, `GET /getSnvCache`) unless skipped, and a deserialized dataset would come without them.
- Option B: own type `SnvLookups` (Domain, built from a `&SnvDataset`), held next to the dataset in `SnvCacheEntry` (`Arc`). The wire shape and the footprint of the dataset stay unchanged.
- Recommendation: option B.

### Open

- Owner approval of the plan (option B and the sections).
