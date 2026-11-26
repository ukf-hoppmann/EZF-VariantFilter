# STORY-009 — Spec

Offene Punkte stehen in den Notizen und in `TASK-041`; sie sind hier nicht entschieden.

## Entschieden (2026-11-25)

- Ohne Filtersettings in der Sitzung zeigt `GET /getSnvTable` alle geladenen Varianten aus der `VariantMap`; mit Settings kommt die Tabelle aus dem Filterergebnis, das bei fehlendem Cache aus den Settings neu gebaut wird. Es gibt keinen Request-Parameter für die Quelle; die bestehende Seitenantwort bekommt das Feld `source: "loaded" | "filtered"`, Fehler bleiben die bestehende Fehlerantwort. Beide Quellen antworten in derselben Form, mit dem Patienten je Zeile (2026-11-26).
- Die Filtersettings werden Teil des Caches (`TASK-038`). Es gibt genau zwei Quellen: `loaded` (keine Settings) und `filtered` (Settings vorhanden, volle oder reduzierte Liste). Reset: Die Filtersettings können none/null sein, dann fällt die Sitzung auf `loaded` zurück (die UI schickt in der Praxis wohl immer Filter; none ist trotzdem eingeplant). Ein `FilterSettings` ohne wirksame Einträge wird nicht besonders behandelt. Filtersettings = null sind der Rückfall, wenn keine Settings mitgeliefert werden (2026-11-26).
- Zeile = Vorkommen. Eine Analyse gehört genau einem Patienten; das ist geprüft (2026-11-26): Die Upload-API kann keine geteilten Analysen anlegen, die DB erzwingt es nicht. Kommt beim Laden doch eine geteilte Analyse vor, ist das ein Fehler an die UI, und es werden keine Daten ausgeliefert (2026-11-26). 
- Zeile = Variante mit ihren allgemeinen Annotationen und den spezifischen je Patient (ersetzt Zeile = Vorkommen). Spezifisch sind die in der Konfiguration genannten Annotationen, alles andere ist allgemein (`NEW-specific-annotations`). Der Rohcache bleibt unverändert. Je Patient und Variante zählt das erste Vorkommen, bis `STORY-004`. Standardreihenfolge: Chromosom, Position, Alt-Allel, dann Ref-Allel und Varianten-Id als Gleichstandsbrecher (2026-11-26). Spaltenschlüssel: Gruppe (`variant`/`general`/`specific`), bei `specific` die Patienten-UUID, und der Annotationsname aus der DB; die UI legt nur die Anzeige fest (2026-11-26).
- Die ungefilterte Liste liegt in keinem eigenen Cache; kein Arbeitscache beim Laden.

## Was und warum

Nach dem Laden sieht man alle geladenen Varianten aller geladenen Patienten ohne Filter in derselben Tabelle (Filter, Sortierung, Seiten) wie das Filterergebnis. Eine Spalte nennt den Patienten jeder Zeile. Der Filterlauf nur mit einfachen Filtern ohne Vererbungsmodus ist eine eigene Story (`STORY-010`).

## Vertrag, den die Oberfläche wünscht

- `GET /getSnvTable` mit einem Parameter, der die Quelle wählt, zum Beispiel `source=loaded` (alle Vorkommen aller geladenen Patienten, ohne Filter) oder `source=filtered` (Standard, heutiges Verhalten).
- Dieselbe Tabellenabfrage (`filter=<base64>`) und dieselbe Antwort; zusätzlich der Patient jeder Zeile, zum Beispiel als eingebaute Spalte `patient_id` für Tabellenfilter und Sortierung.

Die Lösung (Name, Form) legt das Backend fest.

## Heutiger Code (Fakten)

- `Api/mod.rs::get_snv_table`: dekodiert die Abfrage, liest den SNV-Eintrag (`owned_snv_entry`), verlangt ein Filterergebnis derselben Generation (sonst 404 `filtered_result_not_found`), baut oder nutzt die Tabellensicht, schreibt eine Seite per Lookup.
- `Api/table_request.rs`: liest nur den Parameter `filter` der Roh-Query.
- `Application/table_view/`: `build_table_view(dataset, lookups, ids, query, tuning)`, `Column` (eingebaute Spalten `chromosome`, `start_position`, `end_position`, `reference_allele`, `alt_allele` oder eine Annotation), `TablePageResponse`.
- `Application/table_view_cache.rs`: eine Sicht je Sitzung, gültig für Generation, Fingerprint des Filterergebnisses und Fingerprint der Abfrage; hält nur geordnete Ids.
- `Domain/Dataset.rs` und `Lookups.rs`: `VariantMap`, `carried_by(patient)`, `occurrences_of_patient`.

## Randbedingungen

R-CACHE-1 und R-CACHE-5 (nur Ids; der genaue Id-Typ gehört zur Entscheidung über die Zeilenidentität), R-CACHE-3 (Generation), R-SEC-3, R-ERR-4 (ein unbekannter `source`-Wert ist eine fehlerhafte Anfrage; `InvalidTableQuery` wiederverwenden, außer eine andere Meldung ist begründet), R-API-1 (Query-Parameter im Manifest deklarieren), R-CONC-1.

## Betroffene Dateien (erwartet)

`Api/mod.rs`, `Api/table_request.rs`, `Application/table_view/*`, `Application/table_view_cache.rs`, `Domain/SnvFilter.rs`, `docs/development/interfaces/table-view.md`, `docs/techdocs/interfaces.md`, Tests.

## Abnahme

Die Abschlusskriterien von `STORY-009` und ihrer Tasks.
