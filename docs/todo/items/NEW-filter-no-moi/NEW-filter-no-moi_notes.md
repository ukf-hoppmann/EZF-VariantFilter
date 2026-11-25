# NEW-filter-no-moi — Run the filter without an inheritance mode

## State

- Goal/Status: Prepared from the UI request; code checked, not discussed yet. (2026-11-25)
- Next step: Decide the form of "no inheritance mode" and the behaviour with a parent. (2026-11-25)
- Open:
  - New enum value `NONE` (recommended) or optional field (2026-11-25)
  - `NONE` together with `paternal_uuid` or `maternal_uuid`: reject with 400 (recommended) or ignore (2026-11-25)
  - Meaning of the other complex options with `NONE` (`check_for_denovo`, `stringent`, disease flags) (2026-11-25)
  - What the filter response shows per survivor when there is no MOI outcome (2026-11-25)
- Decided:
  - Order: open; concerns the UI's story `STORY-025` (2026-11-25)
  - With no inheritance filter the result stays the variants of the index patient after the simple and custom filters (2026-11-25)
- References: Spec NEW-filter-no-moi_spec.md; `docs/development/interfaces/filter-contract.md`; `TASK-033`

State confirmed after entry 2026-11-25 — Request from the UI and code check (de0ebf3e92a4)

## 2026-11-25 — Request from the UI and code check

### Discussed

- UI request: a filter run with only simple filters (genes, read depth, impact, own column filters) and without inheritance mode. Roles index, father, mother are set only in the filter mask later.
- Code check: `ModeOfInheritance` has `Dom` (default), `Rec`, `CompHet`; `FilterFactory::from_settings` always adds `MoiVariantFilter` or `CompHetFilter` after the simple and custom filters; `run_filter_with` validates that the index and any named parent are loaded and evaluates the index candidates only.
- Option `NONE` as enum value: additive, existing payloads unaffected (the default stays `DOM`), explicit in the request, the UI named `NONE` itself. Option "field optional": changes what a missing key means (today `DOM`), a silent behaviour change for existing callers. Recommendation: `NONE`.
- With `NONE` the family roles have no function; a named parent would be ignored silently, which hides a UI mistake. Recommendation: reject with the existing `InvalidFilterBody` or `InvalidFilterRequest` entry.
- Per-survivor facts: the filter response may carry the MOI outcome of a survivor (`TASK-033`); with `NONE` it has none, so the shape must allow its absence.

### Decided

- See the head.

### Open

- See the head.
