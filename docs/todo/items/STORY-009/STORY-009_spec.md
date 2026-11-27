# STORY-009 — Spec

Stand 2026-11-27 (nach 0.13.0). Der Weg zu den Entscheidungen steht in den Notizen von `STORY-009` und `TASK-041`; offene Punkte stehen dort und in den genannten Tasks.

## Was und warum

Nach dem Laden sieht man alle geladenen Varianten aller geladenen Patienten ohne Filter, in derselben Tabelle (Tabellenfilter, Sortierung, Seiten) und in derselben Form wie das Filterergebnis. Angefordert von der Oberfläche für ihre Story `STORY-025` und die spätere Visualisierung. Der Filterlauf nur mit einfachen Filtern ohne Vererbungsmodus ist eine eigene Story (`STORY-010`).

## Entscheidungen

### Quelle der Tabelle

- Es gibt genau zwei Quellen. `loaded`: Die Filtersettings der Sitzung sind null; die Tabelle zeigt alle geladenen Varianten aus der `VariantMap`. `filtered`: Es gibt Filtersettings; die Tabelle kommt aus dem Filterergebnis, volle oder reduzierte Liste. Fehlt der Filter-Cache (etwa nach 10 Minuten Leerlauf), wird er aus den Settings neu gebaut.
- Das Backend bestimmt die Quelle aus dem Sitzungsstand. Es gibt keinen Request-Parameter dafür, also auch keinen unbekannten Wert.
- Die Filtersettings gehören zum Sitzungsstand im Cache (`TASK-038`, umgesetzt: Teilcache `state`, `clear_applied_filter` für den Reset; der Endpunkt dafür gehört zu dieser Story).
- Filtersettings = null sind der Rückfall, wenn keine Settings mitgeliefert werden, und der Reset auf `loaded`. Die UI schickt in der Praxis wohl immer Filter; null ist trotzdem eingeplant. Ein `FilterSettings` ohne wirksame Einträge wird nicht besonders behandelt und ist `filtered`.
- Die ungefilterte Liste liegt in keinem eigenen Cache; es wird kein Arbeitscache beim Laden gebaut.

### Antwort

- Die Antwort bleibt homogen mit den anderen Endpunkten: Die bestehende Seitenantwort von `GET /getSnvTable` bekommt das Feld `source: "loaded" | "filtered"`. Fehler bleiben die bestehende Fehlerantwort (R-API-3). Kein neuer Umschlag.
- Beide Quellen antworten in derselben Form; sie landen in derselben Tabelle der UI.

### Zeile

- Eine Zeile ist eine Variante (chr/pos/ref/alt) mit ihren allgemeinen Annotationen (einmal je Variante) und den patientenspezifischen Annotationen je Patient, zum Beispiel `{Variante, {allgemein}, {patient1: {spezifisch}}, {patient2: {spezifisch}}}`. Das ersetzt „Zeile = Vorkommen“ vom 2026-11-25.
- Spezifisch sind die in der Konfiguration genannten Annotationsnamen, alles andere ist allgemein. Allgemeine Annotationen kommen über eine eigene Lookup-Map je Variante (Vereinigung über alle geladenen Patienten, nur Ids), nicht vom Index; weichen Patienten voneinander ab, zeigt die Zeile alle Werte, und eine Warnung geht an die UI. Spezifische Annotationen kommen aus einem Lookup je (Patient, Variante), ohne Umweg über das Vorkommen. Einordnung, Warnung und Datenfehler: `TASK-045`.
- Je Patient und Variante zählt das erste Vorkommen, bis `STORY-004` (mehrere Caller).
- Eine Analyse gehört genau einem Patienten (geprüft 2026-11-26: Die Upload-API kann keine geteilten Analysen anlegen, die DB erzwingt es nicht). Kommt beim Laden doch eine geteilte Analyse vor, ist das ein Fehler an die UI, und es werden keine Daten ausgeliefert (`TASK-046`).
- Der Rohcache (`SnvRawData`, `VariantMap`, `SnvLookups`) bleibt unverändert.

### Reihenfolge und Spalten

- Standardreihenfolge, wenn die Tabellenabfrage keine Sortierung nennt: Chromosom, Position, Alt-Allel; dann Ref-Allel und Varianten-Id als Gleichstandsbrecher, damit die Seiten stabil sind.
- Spaltenschlüssel: Gruppe (`variant`, `general`, `specific`), bei `specific` die Patienten-UUID, und der Annotationsname aus der DB (bei `variant` der eingebaute Name wie `chromosome`). Die UI legt nur die Anzeige fest. So sind Index-, Mutter- und Vater-Zygosität verschiedene Spalten, und eingebaute Spalten kollidieren nicht mit Annotationen.

### Cache

- Sitzungs-Cache (`TASK-048`, entschieden 2026-11-27): Die Tabellensicht ist der Teilcache `table_view`; die Filtersettings liegen im Teilcache `state` (`TASK-038`). Die Wortlaute der Regeln werden dort freigegeben.
- R-CACHE-5 (neu gefasst 2026-11-26): Die Tabellensicht hält die geordneten Varianten-Ids der aktuellen Quelle nach Tabellenfilter und Sortierung; gültig für Generation, Quelle, bei `filtered` das Filterergebnis, und Tabellenabfrage. R-CACHE-1 bleibt unverändert.

## Vorarbeiten und Stand (geprüft 2026-11-27, `origin/Development` c75a50a)

| Task | Gehört zu | Stand |
|---|---|---|
| `TASK-041` Entscheidungen | `STORY-009` | erledigt |
| `TASK-048` Sitzungs-Cache | `STORY-007` | erledigt |
| `TASK-038` Filtersettings im `state` | `STORY-007` | erledigt |
| `TASK-046` Ladefehler bei geteilter Analyse | `STORY-011` | erledigt (0.12.3) |
| `TASK-045` Einordnung allgemein/spezifisch, `general_of`, `specific_of`, `key_of` | `STORY-011` | erledigt (0.13.0) |
| `TASK-042` Tabelle umsetzen | `STORY-009` | offen; nicht mehr blockiert |
| `TASK-047` neueste Analyse | `EPIC-001` | offen; unabhängig, blockiert nichts |

## Heutiger Code (Fakten, Stand 2026-11-25; Cache-Teil aktualisiert 2026-11-27)

- `Api/mod.rs::get_snv_table`: dekodiert die Abfrage, liest den SNV-Eintrag (`owned_snv_entry`), verlangt ein Filterergebnis derselben Generation (sonst 404 `filtered_result_not_found`), baut oder nutzt die Tabellensicht, schreibt eine Seite per Lookup.
- `Api/table_request.rs`: liest nur den Parameter `filter` der Roh-Query.
- `Application/table_view/`: `build_table_view(dataset, lookups, ids, query, tuning)`; `Column` mit eingebauten Spalten (`chromosome`, `start_position`, `end_position`, `reference_allele`, `alt_allele`) oder einer Annotation, aufgelöst per Name in `query.rs::resolve_column` (eingebaute zuerst); `TablePageResponse` mit `total`, `offset`, `occurrence_ids`, `raw_data`.
- `Application/session_cache/table_view.rs` (Zugang) und `Application/table_view_cache.rs` (Eintrag, Port): eine Sicht je Sitzung, gültig für Generation, Fingerprint des Filterergebnisses und Fingerprint der Abfrage; hält geordnete Vorkommens-Ids.
- `Application/table_view/columns.rs::annotation`: nimmt bei mehreren Annotationen gleichen Namens still die erste nach Id.
- `Domain/Dataset.rs` und `Lookups.rs`: `VariantMap` (Variante → Patient → Vorkommen), `carried_by(patient)` (erstes Vorkommen je Variante), `occurrences_of_patient`.

## Randbedingungen

R-CACHE-1, R-CACHE-5 (nur Ids), R-CACHE-3 (Generation), R-CACHE-4 (Lookup-Daten beim Laden), R-SEC-3, R-API-3 (Fehlerantwort), R-ERR-1/R-ERR-4 (neue Fehler- oder Warnungsschlüssel begründen), R-CONC-1.

## Betroffene Dateien (erwartet)

`Api/mod.rs`, `Application/table_view/*`, `Application/table_view_cache.rs`, `Domain/SnvFilter.rs`, `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`, Tests.

## Abnahme

Die Abschlusskriterien von `STORY-009` und ihrer Tasks.
