# TASK-022 — Build the filter lookup data once per dataset

## State

- Goal/Status: Implemented and verified; waiting for the owner's confirmation. The lookups (`SnvLookups`) are built at load, kept in the cache entry, and only read by requests; the scope includes every structure a request rebuilt before, and `TASK-030` is folded in. (2026-11-18)
- Next step: Owner confirms `TASK-022`; `TASK-030` is closed together with it. (2026-11-18)
- Open:
  - Which derived facts the UI wants per surviving occurrence: decided to be a later task, created by the owner when the UI is built (2026-11-18)
- Decided:
  - Plan approved by the owner: own type `SnvLookups` (Domain) next to the dataset in `SnvCacheEntry`, id-based, built in `publish_loaded` before `publish` (2026-11-18)
  - The lookup data belongs to the SNV cache entry of the dataset (R-CACHE-4), built when the dataset is loaded (before `publish`, no lock) and counted in the byte budget; replaces the earlier "first filter request" design (owner, 2026-11-18)
  - Dependency changed to `TASK-029`; the projection is already done (2026-11-17)
  - No separate test for the lookup role of the filtered-result cache: `TASK-029` already compares the response built from the ids with the trimmed copy as oracle; it must keep passing (owner, 2026-11-18)
  - The UI fields are not chosen now; the cached lookups stay general by occurrence id, so a field can be added with little effort (owner, 2026-11-18)
  - R-CACHE-4 extended: build at entry creation, immutable entry, new lookup data only in the build step (2026-11-18)
  - Spec: reference to `TASK-027` corrected to `TASK-029`; sections on the lookup role and on extensibility added (2026-11-18)
  - Scope widened to the full list of rebuilt structures; `TASK-030` is folded in and is to be closed together with this task (owner decision, 2026-11-18)
- References: Spec TASK-022_spec.md; TASK-030; STORY-002 notes (2026-11-17); TASK-029; TASK-028

State confirmed after entry 2026-11-18 — Implementation and measurement (ea1946c18314)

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

## 2026-11-18 — Implementation and measurement

### Discussed

- Implemented in the approved sections: `SnvLookups` with tests against scans of the raw data (also on generated trio data); cache entry, `publish`, and the load; the filter engine and the response read the lookups; byte budget, architecture test, and a test that custom columns are validated against the cached names; documentation; R-CACHE-4 no longer provisional.
- Deviations from the plan text, to be seen by the owner: (a) the parent index is kept per patient in the lookups as the first occurrence per SNV class, for all patients of the dataset (as announced); (b) the SNV identity is a small number (`SnvClass`) instead of the borrowed `SnvKey` in the engine, because the cached data cannot borrow from the dataset; (c) where several variants or occurrences compete for the same slot, the smallest id wins, so the result no longer depends on the hash order (before: undefined); (d) the annotation index holds annotation ids only (the occurrence id completes the key), which cut its memory by a third.
- Measured with the ignored benchmark on generated trio data (release build, one machine, one run each, 40 annotations per occurrence), before and after the change:

| Index variants | Filter time (request) | Extra memory peak of a request | Build of the lookups at load | Memory of the lookups (estimate in the cache) |
|---|---|---|---|---|
| 10,000 | 0.41 s to 0.13 s | 28.0 MiB to 9.4 MiB | 0.24 s | 13.1 MiB (22.6 MiB) |
| 50,000 | 3.32 s to 0.83 s | 138.0 MiB to 44.8 MiB | 1.70 s | 62.9 MiB (112.9 MiB) |

  The dataset build (`setup_time`) did not change (1.2 s at 50,000). The result is the same (4,894 kept variants at 50,000). The estimate for the byte budget is about 1.8 times the measured memory (a safe side on purpose). The request still builds the annotation projection for the declared names, which depends on the filter, and the response writer; neither scans the whole annotation map any more.
- Verification: `cargo test --release` passes (all implementation tests, including the architecture rules and the response check against the trimmed-copy oracle). The owner-run functional tests (`functional_filters`, `moi_matrix`) compile; they were not run.

### Decided

- Status set to `Awaiting confirmation`. `TASK-030` is to be closed together with this task (owner's decision of 2026-11-18); it was not changed.
- Test coverage of eviction: the lookups are dropped with the entry (`clear` test) and counted in the byte budget (test); the eviction path removes the same entry object. There is no separate test that evicts by budget and then checks the lookups.

### Open

- None.
