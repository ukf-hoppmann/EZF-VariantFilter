# TASK-012 – Notes: Inline-Tests im VariantFilter nach tests/ verschieben

## State

- Goal/Status: Abgeschlossen; vom Owner bestätigt, in `main` gemergt.
- Next step: Keiner.
- Open:
  - Keine.
- Decided:
  - Inline-Tests über öffentliche Verträge testen; nichts bleibt inline (2026-11-19)
  - Completion criteria auf 62 Tests in 8 Dateien und die Struktur aus `tests/README.md` angepasst (2026-11-19)
  - Die alten Testdateien in `tests/` und `tests/filter/` ziehen in diesem Task mit um (2026-11-19)
  - Molgen-Test wird durch einen Integrationstest über den Fake-Host ersetzt, der den Request an den Host prüft (2026-11-19)
  - Die Regel „Tests mit `on_load()` teilen kein Binary“ ist überholt; `on_load` registriert keinen Logger mehr (2026-11-19)
  - Testzahl: Baseline 382, Endstand 383 bestanden, 5 ignoriert (−1 Duplikat, +1 Endpoint-Test, +1 Architekturtest) (2026-11-19)
  - Die beiden namensgleichen Testpaare sind keine Duplikate; Tests auf verschiedenen Ebenen bleiben (2026-11-19)
- References: Spec `TASK-012_spec.md`; `tests/README.md`; `tests/helpers/fake_host.rs`

State confirmed after entry 2026-11-19 — Abschluss (d48625b9122c)


## 2026-09-23 — Ausgangslage

### Discussed
Die meisten neuen Domain-/Application-Module (`moi.rs`, `filter_settings.rs`,
`derived.rs`, `filtered_cache.rs`) sowie `Api/mod.rs` haben ihre Tests inline
per `#[cfg(test)] mod tests` statt unter `tests/`. Das erschwert eine
einheitliche Übersicht und Ausführung aller VariantFilter-Tests an einem Ort.

### Decided
Ziel ist, dem bereits etablierten Muster in `tests/filter/` (ein
Test-Binary über `tests/filter/main.rs`, gemeinsame Fixtures in
`tests/filter/common.rs`) zu folgen. Tests, die `plugin.on_load()`
aufrufen, dürfen kein Binary teilen, solange die Logger-Registrierung nur
einmal pro Prozess erfolgen darf.

### Open
Für Tests privater Funktionen muss pro Fall entschieden werden, ob sie über
die öffentliche Schnittstelle testbar sind oder bewusst inline bleiben.

## 2026-09-25 — Übernahme in den VariantFilter-Backlog

### Discussed
Das Item lag zuvor als eigenständige Notiz in `EZF-Backend/docs/Anselm/Todo.md`
außerhalb des Claude-Harness-Backlogs.

### Decided
Übernommen als eigenständiger `TASK-012` ohne Parent, da reine
Testorganisation ohne fachliche Auswirkung. Testzahlen (27/15/5/4/1) wurden
gegen den aktuellen Code verifiziert und stimmen exakt.

### Open
Keine neuen.

## 2026-11-19 — Bestandsaufnahme und Vorgehen

### Discussed

- Der Task war veraltet: Das Repo ist das Plugin selbst (kein
  `Plugins/VariantFilter/`), Dateinamen `Moi.rs`/`Derived.rs`, und statt 52
  Tests in 5 Dateien sind es 62 in 8 (`Moi.rs` 29, `filter_settings.rs` 15,
  `Derived.rs` 5, `cache.rs` 4, `filtered_cache.rs` 4, `lib.rs` 3,
  `Api/mod.rs` 1, `Molgen.rs` 1). Das Muster `tests/filter/` ist inzwischen
  die alte Struktur; maßgeblich ist `tests/README.md`.
- Einordnung pro Datei:
  - Nur verschieben (Funktionen sind `pub`): `Moi.rs`, `Derived.rs`,
    `filter_settings.rs`. MOI-Tests bleiben auf Funktionsebene, weil die
    Funktionen die Domänenregeln selbst sind; über die Engine wird MOI schon
    in `filter_engine/moi.rs` und `moi_matrix` getestet.
  - Kleine Anpassung: `cache.rs`, `filtered_cache.rs` vergleichen mit
    privaten Error-Konstruktoren; stattdessen `matches!` auf die Fehlerart.
    `entry_larger_than_memory_budget_is_rejected` dupliziert
    `tests/filtered_cache.rs::an_entry_larger_than_the_budget_is_reported_as_capacity`.
    TTL-Tests mit `sleep` von 5–20 ms können flackern (nur Hinweis).
  - Umschreiben: `lib.rs` greift auf private Cache-Felder zu; neu über
    `IPlugin` und `tests/helpers/fake_host.rs` (Laden, Session schließen,
    Klon, Entladen; Wirkung über „nicht geladen“ beim Filtern). Felder
    öffentlich machen oder Test-Accessoren: abgelehnt, weil die API nur für
    Tests wachsen würde.
  - `Api/mod.rs`: `manifest()` ist `pub(crate)`, aber über
    `IPlugin::manifest()` erreichbar; verschieben.
  - `Molgen.rs`: Der Test baut den `QueryRequest` selbst und prüft seine
    eigenen Werte, ruft den Adapter nicht auf und schützt damit nichts.
    Der Fake-Host ignoriert den eingehenden Request; dass das Plugin nur die
    Spalte `payload` und genau einen Parameter (JSON-Liste der Patienten-IDs)
    anfragt, ist heute ungetestet.
- Zusätzlich: Architekturtest „kein `#[cfg(test)]` in `src/`“; Hinweis auf
  TASK-012 in `tests/README.md` entfernen.

### Decided

- Completion criteria wie vorgeschlagen angepasst (Owner: ja).
- Die alten Testdateien direkt in `tests/` und in `tests/filter/` ziehen in
  diesem Task mit um (Owner: „wenn es geht gerne direkt hier mitmachen“).
  Open von 2026-09-23 (Tests privater Funktionen) erledigt: alle über die
  öffentliche Schnittstelle, nichts bleibt inline.

### Open

- Molgen-Test: über Fake-Host ersetzen oder ersatzlos löschen.

## 2026-11-19 — Molgen-Test und Umsetzung

### Discussed

- Molgen-Test löschen verliert keinen Schutz (er prüft sich selbst).
  Ersetzen schließt die Lücke, dass die Anfrage des Plugins an den Host
  (Parameter, Spalte, SQL) heute ungetestet ist.
- Die Logger-Regel vom 2026-09-23 geprüft: `on_load`/`on_load_with_host`
  registrieren keinen Logger; mehrere Integrationstests in einem Binary
  laden das Plugin bereits mehrfach (z. B. `owner_mismatch_endpoints.rs`).
- Baseline `cargo test`: 382 bestanden, 5 ignoriert, alles grün.

### Decided

- Molgen-Test ersetzen (Owner). Open von 2026-11-19 (Molgen) erledigt.
- Umsetzung in neuen Sessions mit Sonnet (Owner); drei Sessions
  nacheinander, Plan wird jeder Session vollständig mitgegeben.
- Duplikate zwischen `tests/filter/` und `filter_engine/` werden nur
  aufgelistet, nicht gelöscht; der Owner entscheidet danach.

### Open

- Duplikatliste `tests/filter/` ↔ `filter_engine/` (kommt aus Session C).

## 2026-11-19 — Session A

### Discussed

Inline-Tests nur verschoben; Namen und Inhalt unverändert, `use super::*`
durch Importe aus `VariantFilter::…` ersetzt.

| Alt | Neu | Tests |
|---|---|---|
| `src/Domain/Moi.rs` (inline) | `tests/implementation/unit/moi.rs` (`moi`) | 29 |
| `src/Domain/Derived.rs` (inline) | `tests/implementation/unit/derived.rs` (`derived`) | 5 |
| `src/Application/filter_settings.rs` (inline) | `tests/implementation/unit/filter_settings.rs` (`filter_settings`) | 15 |

Gemessen: `cargo test` 382 bestanden, 5 ignoriert; Unittests aus
`src/lib.rs` 62 → 13.

### Decided

- §3: `src/Api/mod.rs` inline `manifest_exports_only_the_public_snv_routes` →
  `tests/implementation/integration/plugin_lifecycle.rs` (`plugin_lifecycle`, 1 Test),
  Manifest über `CreatePlugin().manifest()`. `LoadRequest` ist privat und
  `LoadSnvDataRequest` verlangt zusätzlich `session_key`/`user_id`, passt also
  nicht zum Beispiel-JSON; der Test nutzt eine lokale Struct mit nur
  `patient_ids` (Owner: auf `LoadSnvDataRequest` umstellen, so gelöst).
- Gemessen nach §3: 382 bestanden, 5 ignoriert; lib-Unittests 13 → 12.

## 2026-11-19 — Session B

### Discussed

| Alt | Neu | Tests |
|---|---|---|
| `src/Api/mod.rs` (inline) `manifest_exports_only_the_public_snv_routes` | `tests/implementation/integration/plugin_lifecycle.rs` (`plugin_lifecycle`), Manifest über `IPlugin::manifest()` | 1 |
| neu: `the_load_example_of_the_manifest_is_accepted_by_the_load_endpoint` | `plugin_lifecycle` | 1 |
| `src/lib.rs` (inline, 3), über `IPlugin` umgeschrieben, Namen unverändert | `plugin_lifecycle` | 3 |
| `src/Application/cache.rs` (inline, 4) + `tests/snv_cache.rs` (7) | `tests/implementation/unit/snv_cache.rs` (`snv_cache`) | 11 |
| `src/Application/filtered_cache.rs` (inline, 4, davon 1 entfallen) + `tests/filtered_cache.rs` (8) | `tests/implementation/unit/filtered_cache.rs` (`filtered_cache`) | 11 |
| `src/Adapters/Reading/Molgen.rs` (inline, 1; prüfte sich selbst) | `tests/implementation/integration/load_database_request.rs`: `the_load_asks_the_host_only_for_the_payload_of_the_requested_patients` | 1 |

- `tests/snv_cache.rs` und `tests/filtered_cache.rs` gelöscht.
- `fake_host` merkt sich den letzten Datenbank-Request (thread-lokal) und bietet `last_database_request()`; Verhalten für bestehende Tests unverändert.
- „Nicht geladen“ in den Lebenszyklus-Tests = 404 `snv_cache_not_found` bei `filter` und `get_table`.
- Gegenprobe Molgen: Spaltenname in `Molgen.rs` testweise auf `payloadX` geändert; der Test wurde rot (`left: payloadX`, `right: payload`), Änderung zurückgesetzt, nicht committet.
- Docs: `architecture.md` (R-CACHE-3), `filter-contract.md`, `snv-load.md` (nur der `snv_cache`-Verweis; `plugin_load`/`snv_load` folgen in Session C).
- Messung: `cargo test` 382 bestanden, 5 ignoriert; Unittests aus `src/lib.rs` 13 → 0. `src/` enthält kein `#[cfg(test)]` mehr.

### Decided

- Merge mit Remote: Der Remote-Stand enthielt bereits eine Fassung von §3 (Commit c980d24, lokale Struct statt `LoadRequest`, 1 Test). Ersetzt durch die Fassung dieser Session (Owner-Entscheidung im Auftrag: Beispiel als `serde_json::Value`, plus Test gegen den Load-Endpoint); der Test `manifest_exports_only_the_public_snv_routes` behält Namen und Aussagen. Die §3-Beschreibung im Eintrag Session A ist damit überholt.
- `LoadRequest` bleibt privat (Owner-Regel: öffentliche Verträge, keine Sichtbarkeit nur für Tests). Das Open aus Session A (LoadRequest) ist damit erledigt: Das Lade-Beispiel wird als `serde_json::Value` auf `patient_ids` (2 Einträge) geprüft und zusätzlich als Body an `/loadSnvData` geschickt; abgelehnt werden darf es nicht mit 400 `invalid_snv_request`.
- §3 und §5 liegen in einem Commit (dieselbe Datei `plugin_lifecycle.rs`); Zwischenstand 383 wurde gemessen, Endstand nach §4 382.

### Open

- Keine neuen.

## 2026-11-19 — Session C

### Discussed

Zuordnung alt → neu (Sessions A, B, C zusammen). Testnamen sind unverändert,
außer bei den als „neu“ oder „umgeschrieben“ markierten.

**Die 62 Inline-Tests**

| Alt (inline) | Neu | Tests |
|---|---|---|
| `src/Domain/Moi.rs` | `tests/implementation/unit/moi.rs` (`moi`) | 29 |
| `src/Domain/Derived.rs` | `tests/implementation/unit/derived.rs` (`derived`) | 5 |
| `src/Application/filter_settings.rs` | `tests/implementation/unit/filter_settings.rs` (`filter_settings`) | 15 |
| `src/Application/cache.rs`: `ttl_expires_idle_sessions`, `current_refreshes_idle_ttl`, `max_sessions_evicts_the_least_recently_used_idle_session`, `active_sessions_are_not_evicted_when_capacity_is_full` | `tests/implementation/unit/snv_cache.rs` (`snv_cache`), gleiche Namen | 4 |
| `src/Application/filtered_cache.rs`: `ttl_expires_idle_results`, `current_refreshes_idle_ttl`, `max_sessions_evicts_the_least_recently_used_result` | `tests/implementation/unit/filtered_cache.rs` (`filtered_cache`), gleiche Namen | 3 |
| `src/Application/filtered_cache.rs`: `entry_larger_than_memory_budget_is_rejected` | entfallen (Duplikat von `an_entry_larger_than_the_budget_is_reported_as_capacity`) | 1 |
| `src/lib.rs`: `plugin_instances_keep_both_caches_independent_and_close_only_their_session`, `plugin_clone_starts_with_empty_instance_caches`, `unload_clears_both_instance_caches` | `tests/implementation/integration/plugin_lifecycle.rs`, über `IPlugin` und Fake-Host umgeschrieben, gleiche Namen | 3 |
| `src/Api/mod.rs`: `manifest_exports_only_the_public_snv_routes` | `plugin_lifecycle`, über `IPlugin::manifest()` | 1 |
| `src/Adapters/Reading/Molgen.rs` (prüfte sich selbst) | ersetzt durch `the_load_asks_the_host_only_for_the_payload_of_the_requested_patients` in `tests/implementation/integration/load_database_request.rs` (`load_database_request`) | 1 |
| Summe | | 62 |

**Alte Testdateien**

| Alt | Neu | Tests |
|---|---|---|
| `tests/snv_cache.rs` | `tests/implementation/unit/snv_cache.rs` (zusammen mit cache inline: 11) | 7 |
| `tests/filtered_cache.rs` | `tests/implementation/unit/filtered_cache.rs` (zusammen mit inline: 11) | 8 |
| `tests/filter/common.rs` | `tests/helpers/filter_fixtures.rs` (Modulname `common`, 9 `#[path]`-Verweise angepasst) | — |
| `tests/filter/{simple,complex,custom,comparators,pipeline}.rs` | `tests/implementation/unit/filter_engine/run/` (Modul `run` im Binary `filter_engine`; Tests heißen jetzt `run::…`) | 48 |
| `tests/filter/main.rs` | entfallen (Binary `filter` entfällt) | — |
| `tests/snv_load.rs` | `tests/implementation/unit/snv_loader.rs` (`snv_loader`) | 5 |
| `tests/snv_raw_data.rs` | `tests/implementation/unit/snv_raw_data.rs` (`snv_raw_data`) | 10 |
| `tests/plugin_load.rs` (2) + 6 Lade-Tests und Test-Double `Source` aus `tests/process_tracker_redesign.rs` | `tests/implementation/unit/load.rs` (`load`) | 8 |
| `tests/process_tracker_redesign.rs`: `manifest_uses_endpoint_local_services_without_protocol_functions`, `plugin_lifecycle_has_no_protocol_operation`, `session_close_rejects_an_empty_opaque_identifier` | `plugin_lifecycle` (kein Namenskonflikt) | 3 |
| neu (Session B): `the_load_example_of_the_manifest_is_accepted_by_the_load_endpoint` | `plugin_lifecycle` | 1 |
| neu (Session C): `source_files_contain_no_tests` | `tests/implementation/unit/architecture_rules.rs` | 1 |

Direkt in `tests/` liegen nur noch `README.md` und Ordner.

**Testzahlen** (`cargo test`): Baseline 382 bestanden, 5 ignoriert; nach §7
382/5 (`filter` 48 → `filter_engine` 99 → 147); nach §8 382/5; nach §9
383/5. `Running unittests src/lib.rs`: 0 Tests. `cargo test --test moi_matrix`
und `--test functional_filters -- --nocapture` bauen und laufen.

**Architekturtest:** zuerst geschrieben und mit einem testweise eingefügten
`#[cfg(test)]` in `src/Support/mod.rs` rot gesehen (zurückgesetzt, nicht
committet). Das Abschneiden ab dem ersten `#[cfg(test)]` in `architecture_rules.rs`
(`take_while`) entfernt; alle 10 Architekturtests grün. Neue Regel R-LAYER-4 in
`architecture.md`.

**Docs:** `tests/README.md` (aktueller Stand), `filter-contract.md`,
`snv-load.md`, `README.md` (Testbefehle: `process_tracker_redesign` →
`plugin_lifecycle`, `snv_load` → `snv_loader`). Specs offener Items nennen keine
alten Pfade (`TASK-034` ist archiviert, `TASK-006`-Notes und alte Daily-Reports
bleiben unverändert).

**Duplikatliste** (nichts gelöscht). Ebenen: `run/` = ganze Engine über
`run_filter` mit `FilterSettings`; `filters.rs` = ein einzelner Filter auf
einer Variante; `moi.rs` = `MoiVariantFilter` direkt.

| Paar | Geprüft | Einschätzung |
|---|---|---|
| `run::complex::dom_duo_keeps_a_variant_inherited_from_the_father` ↔ `moi::dom_duo_keeps_a_variant_inherited_from_the_father` | Duo mit het/het, DOM behält die Variante; einmal über die Engine, einmal am Filter | Gleiches Verhalten, andere Ebene; Namensgleichheit. Löschen möglich, wenn der Engine-Lauf nicht extra stehen soll |
| `run::complex::dom_duo_excludes_a_de_novo_variant_when_flag_is_off` ↔ `moi::dom_duo_gates_a_de_novo_variant_by_the_flag` | De-novo-Variante im Duo, Flag aus/an | Überlappung (`moi` prüft zusätzlich Flag an); andere Ebene |
| `run::complex::dom_index_only_{keeps_a_heterozygous,excludes_a_homozygous}…` ↔ `moi::dom_index_only_keeps_a_heterozygous_variant_and_rejects_a_homozygous_one` | DOM ohne Eltern | Echtes Duplikat im Verhalten, andere Ebene (`moi` fasst beide Fälle in einem Test) |
| `run::complex::stringent_rejects_every_match_while_gene_moi_is_not_known` ↔ `moi::stringent_rejects_a_match_while_the_gene_moi_is_not_known` | stringent ohne bekannte Gen-MOI | Echtes Duplikat im Verhalten, andere Ebene |
| `run::complex::comp_het_*` (7, z. B. `comp_het_ignores_two_het_variants_in_different_genes`, `comp_het_index_only_keeps_both_variants_of_a_matching_pair`) ↔ `moi::comp_het::{variants_in_different_genes_are_dropped, only_the_variants_of_a_matching_pair_survive, duo_*}` | Paarbildung, Duo-Flags | Teilweise gleiche Fälle (Gen-Trennung, passendes Paar, Duo mit Vater/Mutter), andere Ebene; Trio-Fälle nur in `run::` |
| `run::simple::impact_filter_*` (4) ↔ `filters::impact::{a_matching_severity_is_kept, a_different_severity_is_rejected, a_variant_without_a_recognizable_consequence_is_rejected, the_highest_of_several_consequences_decides}` | Impact-Filter, vier gleiche Fälle | Echte Duplikate im Verhalten, andere Ebene (Engine mit Settings gegen Einzelfilter) |
| `run::simple::read_depth_filter_*` (2) ↔ `filters::read_depth::{a_depth_below_the_minimum_is_rejected, a_depth_at_the_minimum_is_kept, a_variant_without_a_derivable_depth_is_kept}` | Mindesttiefe, ohne ableitbare Tiefe | Überlappung, andere Ebene |
| `run::simple::panel_filter_*` (2), `lookup_filter_keeps_only_variants_in_the_lookup_genes` ↔ `filters::genes::*` | Panel (Groß/Kleinschreibung, außerhalb) und Lookup-Gene | Überlappung, andere Ebene |
| `run::custom::*` (z. B. `a_variant_without_the_column_is_excluded`, `string_comparisons_ignore_case`) ↔ `filters::custom_column::{a_missing_column_does_not_satisfy_the_comparison, strings_are_compared_ignoring_case, a_value_that_cannot_be_parsed_does_not_match, …}` | Custom-Spalte: fehlende Spalte, Groß/Klein, nicht parsebarer Wert | Überlappung, andere Ebene; `run::custom` deckt mehr Operatoren/Typen ab |
| `pipeline::the_result_does_not_depend_on_the_block_size` ↔ `runner::the_result_does_not_depend_on_the_block_size` (beide in `filter_engine/`, nicht in `run/`) | Blockgröße ändert das Ergebnis nicht; `pipeline` mit Fixture-Daten über alle MOI-Modi, `runner` mit Test-Filter | Gleicher Name, andere Ebene |

Ohne Gegenstück in den übrigen Modulen: `run::comparators::*` (11),
`run::pipeline::rejects_*` (3).

### Decided

- Keine neuen Entscheidungen; die Duplikate werden nicht gelöscht, bis der Owner entscheidet.
- R-LAYER-4 als neue Regel (statt Erweiterung einer bestehenden), im Abschnitt „Plugin structure“.

### Open

- Welche der Duplikate gelöscht werden (Owner).

## 2026-11-19 — Prüfung der namensgleichen Testpaare

### Discussed

- Owner-Auftrag: die zwei namensgleichen Paare prüfen und Duplikate in
  einer neuen Session beheben.
- `run::complex::dom_duo_keeps_a_variant_inherited_from_the_father` ↔
  `moi::dom_duo_keeps_a_variant_inherited_from_the_father`: gleicher
  fachlicher Fall (Index het, Vater het, DOM, Duo), aber andere Ebene. `run`
  geht über `run_filter` mit `FilterSettings` (Settings → Factory → Engine
  → Zählung), `moi` prüft `MoiVariantFilter::dom` allein. Kein Duplikat:
  `run` findet Fehler in der Verdrahtung, `moi` im Filter.
- `pipeline::the_result_does_not_depend_on_the_block_size` ↔
  `runner::the_result_does_not_depend_on_the_block_size`: beide lagen schon
  vor TASK-012 in `filter_engine/` (nicht aus `tests/filter/`). `pipeline`
  prüft `run_filter_with` mit echten Filtern und allen drei MOI-Modi
  (inkl. COMP_HET als Set-Stufe), `runner` den Stage-Runner mit einem
  synthetischen Filter und Blockgrößen um die Datengrenze. Kein Duplikat.
- Die übrigen Paare aus der Liste von Session C sind nach deren eigener
  Einschätzung ebenfalls „andere Ebene“.

### Decided

- Nichts wird gelöscht oder umbenannt; Namensgleichheit in verschiedenen
  Modulen ist eindeutig über den Modulpfad. Open von 2026-11-19
  (Duplikate) erledigt. Bestätigung des Owners für den Abschluss ohne
  Fix-Session steht aus.

### Open

- Keine.

## 2026-11-19 — Abschluss

### Discussed

- Owner zum Ergebnis der Duplikatprüfung: „ja, completed und mergen“.

### Decided

- TASK-012 `Completed`, archiviert; Branch `claude/great-noether-ahzzqd`
  wird in `main` gemergt. Keine Release: nur Tests, Test-Konfiguration in
  `Cargo.toml` und Dokumentation (SemVer-Stufe „none“).

### Open

- Keine.
