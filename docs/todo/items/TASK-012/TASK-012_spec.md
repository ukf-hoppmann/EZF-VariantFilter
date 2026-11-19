# TASK-012 — Spec: Alle Tests in die Teststruktur von tests/README.md

## Was und warum

Alle Tests liegen unter `tests/` in der Struktur von `tests/README.md`
(Skill `harness-testing`: keine Inline-Tests). Tests prüfen öffentliche
Verträge (`pub`-Funktionen der Crate, `IPlugin`, Endpoints), nicht Interna.

## Ausgangslage (2026-11-19)

- 62 Inline-Tests: `src/Domain/Moi.rs` 29, `src/Application/filter_settings.rs` 15,
  `src/Domain/Derived.rs` 5, `src/Application/cache.rs` 4,
  `src/Application/filtered_cache.rs` 4, `src/lib.rs` 3, `src/Api/mod.rs` 1,
  `src/Adapters/Reading/Molgen.rs` 1.
- Alte Testdateien außerhalb der Struktur: `tests/filter/` (main, common,
  simple, complex, custom, comparators, pipeline), `tests/filtered_cache.rs`,
  `tests/snv_cache.rs`, `tests/snv_load.rs`, `tests/plugin_load.rs`,
  `tests/snv_raw_data.rs`, `tests/process_tracker_redesign.rs`.
- Baseline `cargo test`: 382 bestanden, 5 ignoriert (Zielzahl am Ende: 383).

## Zielablage

| Quelle | Ziel | `[[test]]` name |
|---|---|---|
| `Moi.rs` inline | `tests/implementation/unit/moi.rs` | `moi` |
| `Derived.rs` inline | `tests/implementation/unit/derived.rs` | `derived` |
| `filter_settings.rs` inline | `tests/implementation/unit/filter_settings.rs` | `filter_settings` |
| `cache.rs` inline + `tests/snv_cache.rs` | `tests/implementation/unit/snv_cache.rs` | `snv_cache` |
| `filtered_cache.rs` inline + `tests/filtered_cache.rs` | `tests/implementation/unit/filtered_cache.rs` | `filtered_cache` |
| `lib.rs` inline (umgeschrieben), `Api/mod.rs` inline, neuer Test „Lade-Beispiel des Manifests“, Lebenszyklus-/Manifest-/Session-Tests aus `process_tracker_redesign.rs` | `tests/implementation/integration/plugin_lifecycle.rs` | `plugin_lifecycle` |
| `Molgen.rs` inline (ersetzt) | `tests/implementation/integration/load_database_request.rs` | `load_database_request` |
| `tests/snv_load.rs` | `tests/implementation/unit/snv_loader.rs` | `snv_loader` |
| `tests/plugin_load.rs` + Lade-Tests aus `process_tracker_redesign.rs` | `tests/implementation/unit/load.rs` | `load` |
| `tests/snv_raw_data.rs` | `tests/implementation/unit/snv_raw_data.rs` | `snv_raw_data` |
| `tests/filter/{simple,complex,custom,comparators,pipeline}.rs` | `tests/implementation/unit/filter_engine/run/` (Modul `run` im Binary `filter_engine`) | — |
| `tests/filter/common.rs` | `tests/helpers/filter_fixtures.rs` (alle `#[path]`-Verweise angepasst, Modulname `common`) | — |

## Regeln für die Umstellung

- Testnamen bleiben erhalten, außer bei umgeschriebenen Tests (`lib.rs`,
  `Molgen.rs`).
- Fehlervergleiche gegen private Konstruktoren werden zu `matches!` auf die
  Variante von `VariantFilterError` (z. B. `CacheCapacity { .. }`).
- `filtered_cache.rs::entry_larger_than_memory_budget_is_rejected` entfällt
  (Duplikat von `an_entry_larger_than_the_budget_is_reported_as_capacity`).
- `lib.rs`-Tests über `IPlugin` mit `tests/helpers/fake_host.rs`:
  Session schließen, Klon (`to_box()`), Entladen; geprüft über die Antwort
  von `/filterSnvData` bzw. `/getSnvTable` („nicht geladen“), nicht über
  Cache-Felder. Keine Felder oder Accessoren nur für Tests.
- Molgen-Ersatz: `fake_host` merkt sich den letzten Datenbank-Request
  (thread-lokal, wie `PAYLOAD_OVERRIDE`); der Test prüft nach
  `/loadSnvData` mit zwei Patienten: genau ein Parameter = JSON-Liste dieser
  IDs (Text), Spalten = nur `payload` (Text), Statement = Inhalt von
  `sql/snv_loaded.sql`.
- Kein Produktivcode ändert sein Verhalten; Sichtbarkeiten in `src/` werden
  nicht erweitert.
- Duplikate `tests/filter/` ↔ `filter_engine/` werden nur aufgelistet
  (Notizen, Open), nicht gelöscht.

## Abschluss

- Architekturtest in `tests/implementation/unit/architecture_rules.rs`:
  keine Datei unter `src/` enthält `#[cfg(test)]` oder `#[test]`.
- Docs aktualisiert: `tests/README.md`, `docs/development/architecture.md`
  (R-CACHE-3, neu R-LAYER-4), `docs/development/interfaces/filter-contract.md`,
  `docs/development/interfaces/snv-load.md`, `README.md` (Testbefehle).
- `cargo test`: 383 bestanden, 5 ignoriert (382 Baseline + 1 Endpoint-Test aus
  §3 − 1 Duplikat + 1 Architekturtest), keine Unittests mehr aus `src/lib.rs`.
- Zuordnungsliste alt → neu in den Notizen.
