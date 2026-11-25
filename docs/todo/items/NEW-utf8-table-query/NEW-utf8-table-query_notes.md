# NEW-utf8-table-query — Prove that the table query accepts UTF-8 base64 with umlauts

## State

- Goal/Status: Prepared; by reading the decoder, UTF-8 should already work; the proof is missing. (2026-11-25)
- Next step: Write the tests (test first); fix only if one fails. (2026-11-25)
- Open:
  - Whether a Latin-1 payload that happens to be valid UTF-8 (such as `Ã¶`) needs a rule (2026-11-25)
- Decided:
  - Test first, as the owner asked for a test as proof (2026-11-25)
- References: `src/Api/table_request.rs`; `tests/implementation/unit/table_request.rs`; `NEW-unicode-case-compare`

State confirmed after entry 2026-11-25 — Request from the UI and code check (dd5dc134463a)

## 2026-11-25 — Request from the UI and code check

### Discussed

- The UI's shared table encodes the table query as base64 of UTF-8 (not `btoa` of Latin-1). The docs of `decode_table_query` mention only Latin-1 from `btoa`.
- Code check: after the transport clean-up, the bytes are decoded with `String::from_utf8`; only if that fails every byte is read as one Latin-1 character. UTF-8 text with umlauts is therefore read as UTF-8. The test file covers Latin-1 (`Größe`) but not UTF-8 with umlauts.
- Residual ambiguity: Latin-1 text that is also valid UTF-8 (a sequence such as `Ã¶`) is read as UTF-8. This is practically irrelevant once the UI sends UTF-8; `btoa` cannot send characters above 0xFF anyway.
- Related finding: text comparison is case-insensitive for ASCII only, which affects umlauts in filters (`NEW-unicode-case-compare`).

### Decided

- Test first.

### Open

- See the head.
