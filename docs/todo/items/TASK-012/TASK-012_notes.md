# TASK-012 – Notes: Inline-Tests im VariantFilter nach tests/ verschieben

## State

- Goal/Status: In Umsetzung; Plan in drei aufeinanderfolgenden Sonnet-Sessions (A, B, C) auf dem Branch `claude/great-noether-ahzzqd`.
- Next step: Session B (Session A hat §1 und §2 erledigt; §3 `Api/mod.rs` wartet auf Entscheidung zu `LoadRequest`, siehe Open).
- Open:
  - `Api/mod.rs::manifest_exports_only_the_public_snv_routes` parst das Beispiel in `LoadRequest` (privat in `src/Api/mod.rs:66`, nirgends exportiert); Test blieb inline, bis Owner entscheidet (2026-11-19)
  - Welche Tests in `tests/filter/` und `tests/implementation/unit/filter_engine/` echte Duplikate sind; Liste kommt aus Session C, gelöscht wird erst nach Freigabe (2026-11-19)
- Decided:
  - Inline-Tests über öffentliche Verträge testen; nichts bleibt inline (2026-11-19)
  - Completion criteria auf 62 Tests in 8 Dateien und die Struktur aus `tests/README.md` angepasst (2026-11-19)
  - Die alten Testdateien in `tests/` und `tests/filter/` ziehen in diesem Task mit um (2026-11-19)
  - Molgen-Test wird durch einen Integrationstest über den Fake-Host ersetzt, der den Request an den Host prüft (2026-11-19)
  - Die Regel „Tests mit `on_load()` teilen kein Binary“ ist überholt; `on_load` registriert keinen Logger mehr (2026-11-19)
  - Testzahl als Maßstab: Baseline 382 bestanden, 5 ignoriert; Ziel ebenfalls 382 (−1 Duplikat, +1 Architekturtest) (2026-11-19)
- References: Spec `TASK-012_spec.md`; `tests/README.md`; `tests/helpers/fake_host.rs`

State confirmed after entry 2026-11-19 — Session A (3969ddda3a01)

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

§3 (`Api/mod.rs`) nicht umgesetzt: `LoadRequest` ist privat, der Test
bleibt vorerst inline (lib-Unittests 13 statt 12).

### Open

- `LoadRequest` für den Manifest-Test: Test auf `Domain::SnvLoad::LoadSnvDataRequest` umstellen oder Typ öffentlich machen?

