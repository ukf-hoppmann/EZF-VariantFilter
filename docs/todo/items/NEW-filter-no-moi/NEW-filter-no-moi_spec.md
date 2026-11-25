# NEW-filter-no-moi — Spec

Open points are in the notes; they are not decided here.

## What and why

The UI wants a filter run with only the simple filters and custom column filters, before roles and an inheritance mode are chosen. Today `mode_of_inheritance` always selects an inheritance filter.

## Requested by the UI

`mode_of_inheritance` optional or the value `NONE`: no inheritance filter; the result stays the variants of the index patient after the simple filters.

## Proposed form (to be confirmed)

- New value `NONE` of `ModeOfInheritance` (serialized `NONE`, `SCREAMING_SNAKE_CASE`); the default stays `DOM`.
- `FilterFactory::from_settings` adds no complex filter for `NONE`.
- Validation: parent ids together with `NONE` are rejected (to be confirmed).

## Current code (facts)

- `Domain/SnvFilter.rs`: `ModeOfInheritance { Dom (default), Rec, CompHet }`, `ComplexFilterParameter`, `FilterSettings`.
- `Application/filter_engine/factory.rs`: the `match` on the mode always pushes a filter.
- `Application/filter_engine/mod.rs::run_filter_with`: validates the index and parents, builds `PreparedDataset` for the index, runs `FilterMain`.
- `Application/filter_settings.rs`: validation of the settings.

## Constraints

R-LAYER-3 (the contract type stays in `Domain/SnvFilter.rs`), R-ERR-4 (reuse existing entries for the rejection), `filter-contract.md` is the binding contract document and changes in the same step; the settings fingerprint of the filtered cache changes with the new value without further work.

## Affected files (expected)

`Domain/SnvFilter.rs`, `Application/filter_engine/factory.rs`, `Application/filter_settings.rs`, `Application/filter_engine/complex.rs` (only if the enum is matched there), `docs/development/interfaces/filter-contract.md`, `docs/techdocs/interfaces.md`, tests under `tests/functional/filters` and `tests/implementation/`.

## Acceptance

The completion criteria of `NEW-filter-no-moi`.
