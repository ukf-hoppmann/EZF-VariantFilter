# NEW-unicode-case-compare — Decide on Unicode case-insensitive text comparison

## State

- Goal/Status: Finding while checking umlauts; decision needed, not discussed yet. (2026-11-25)
- Next step: Decide Unicode case folding or ASCII only. (2026-11-25)
- Open:
  - Unicode folding (`to_lowercase`, allocation per comparison, or a char-wise comparison) or ASCII only with the limit documented (2026-11-25)
  - Whether the comparison of gene names (`any_in_text`) and custom filters follow the same rule (2026-11-25)
  - Effect on the filter benchmark (the byte comparison avoids allocation on purpose) (2026-11-25)
- Decided:
  - Nothing yet (2026-11-25)
- References: `src/Application/filter_engine/comparators.rs`; `NEW-utf8-table-query`

State confirmed after entry 2026-11-25 — Finding (a25a636a9766)

## 2026-11-25 — Finding

### Discussed

- `compare_text` and `any_in_text` use `eq_ignore_ascii_case` and a byte window search: no panic on non-ASCII text (no slicing at char boundaries; checked), but `ö` never equals `Ö`, and `ß` never equals `SS`. The docs say only "case-insensitive in the first release".
- Option 1, Unicode folding: correct for German text; costs more per comparison and the earlier measurements avoided allocation. A char-wise comparison without allocation is possible.
- Option 2, ASCII only: no cost; document it in the filter contract. Gene names and annotation values from the sources are mostly ASCII, free text columns may not be.
- Recommendation: decide after the owner sees which columns carry non-ASCII text in real data.

### Decided

- Nothing.

### Open

- See the head.
