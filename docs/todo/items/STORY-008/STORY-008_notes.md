# STORY-008 — Analysen eines Patienten anbieten und gezielt laden

## State

- Goal/Status: Story umgebaut zum zweistufigen Ablauf Analysen abfragen, dann gezielt laden; Spec aktuell, Entscheidungen offen. (2026-12-09)
- Next step: Offene Punkte mit dem Projektinhaber entscheiden, dann Umsetzung planen und in Tasks teilen. (2026-12-09)
- Open:
  - `has_snv_data` je Analyse: mindestens eine SNV-Zeile (Empfehlung) oder nur „Analyse existiert“ (2026-12-09)
  - Laden einer Analyse ohne genetische Daten: Fehler, `not_loaded` mit Warnung oder leerer Datensatz (2026-12-09)
  - Form der Ladeanfrage: eine Auswahl oder Liste von Paaren; `patient_ids` weiter akzeptieren oder nicht (2026-12-09)
  - Endpunktname, Sortierung, Anzeigefelder der Proben, Namen von Pipeline und Referenzgenom (2026-12-09)
  - Fehlereintrag bei fehlgeschlagenem Lesen der Analysenliste (2026-11-25)
  - `TASK-007` und `TASK-047` sind durch diese Story überholt; Zurückweisen oder Umhängen ist Sache des Projektinhabers (2026-12-09)
- Decided:
  - Ablauf: Patient suchen, Analysen abfragen und wählen (bei einer vorausgewählt), mit Patient und Analyse laden, danach aus dem Cache lesen (2026-12-09)
  - Die Prüfung auf genetische Daten gehört in die Analysenliste, nicht in eine Patientenliste; `POST /checkSnvAvailability` entfällt (2026-12-09)
  - `getSnvTable` bleibt unverändert; es gehört zur UI-Story `STORY-025` (2026-12-09)
  - Analysenliste nur lesend, kein Cache wird geändert (2026-11-25)
- References: Spec STORY-008_spec.md; `/loadSnvData` in `docs/development/interfaces/snv-load.md`; `TASK-007`, `TASK-047`

State confirmed after entry 2026-12-09 — Umbau auf zweistufiges Laden mit Analysenauswahl (2b0df0db31cc)

## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Wunsch der Oberfläche: bei jedem Treffer und jedem Chip anzeigen, ob SNV-Daten vorliegen, damit Patienten ohne Daten nicht geladen werden; heute bricht ein Patient ohne Analyse den ganzen Ladevorgang ab (`not_loaded`, `NO_ANALYSIS_FOUND`).
- Codeprüfung: Das Laden wählt je Patient die erste Analyse über `samples → sequences → seq_ana_maps → analyses` (`sql/snv_loaded.sql`); derselbe Join liefert `analysis_count`. Das Laden liest über einen Port (`SnvLoadSource`), implementiert in `Adapters/Reading/Molgen.rs`; die Prüfung braucht einen zweiten, nur lesenden Port und ein SQL-Asset (R-API-4: gebundene Parameter, SQL nur aus `sql/`). Die Validierung (leer, Doppelte) gibt es in `validate_request`.
- Bedeutung von `has_snv_data`: „Eine Analyse existiert“ entspricht genau dem, was das Laden abbrechen lässt, und ist billig. „Mindestens eine SNV-Zeile“ ist wörtlicher, braucht aber je Patient eine Zählung über die Variantentabellen; eine Analyse ohne SNVs würde dann vom Verhalten beim Laden abweichen. Empfehlung: Analyse existiert; in der Doku klar benennen.
- `analysis_count` größer als 1 heißt: Das Laden nimmt `analyses[0]` (siehe `TASK-007`).
- Das Laden prüft heute nicht, welche Patienten ein Nutzer sehen darf (`_user_id` wird in `MolgenSnvSource` nicht benutzt); die Prüfung erbt das. Einen Satz in der Doku wert.
- Fehlereintrag: Ein fehlgeschlagenes Lesen wird auf `LoadFailed` mit der Nutzermeldung „The SNV data could not be loaded“ abgebildet; für diesen Aufruf ist die Meldung falsch, daher kann R-ERR-4 einen eigenen Eintrag rechtfertigen.

### Decided

- Nichts über den Kopf hinaus.

### Open

- Siehe Kopf.

## 2026-12-09 — Umbau auf zweistufiges Laden mit Analysenauswahl

### Discussed

- Abgestimmter Ablauf mit der Oberfläche: Patient über `PatientSearch`; Analysen des Patienten (Id, Datum, Pipeline, Referenzgenom, Proben) abfragen und eine wählen, bei nur einer vorausgewählt; `loadSnvData` mit Patient und Analyse; `getSnvTable` liest danach aus dem Cache (UI-Story `STORY-025`).
- Die Prüfung, ob eine Analyse genetische Daten enthält, gehört direkt in die Analysenliste. Damit ersetzt sie die bisherige Vorabprüfung für Patientenlisten (`POST /checkSnvAvailability`) dieser Story.
- Optionen für den Zuschnitt: (a) eine neue Story neben `STORY-008` und diese verwerfen; (b) `STORY-008` umbauen. Gewählt (b), wie vom Projektinhaber angeregt: gleiche Wurzel (Oberfläche will vor dem Laden wissen, was ladbar ist), gleiche Dateien, gleicher Vertrag `/loadSnvData`; eine Story statt zwei, die sich gegenseitig blockieren. Die Teilung in Tasks (Analysenliste, geänderte Ladeanfrage) folgt bei der Umsetzungsplanung.
- Überschneidungen: `TASK-007` (EPIC-004, explizite Analyseauswahl, UI und API) ist inhaltlich in dieser Story aufgegangen; `TASK-047` (neueste Analyse automatisch wählen) wird gegenstandslos, weil die automatische Wahl entfällt. Beide sind offen und nicht begonnen.
- `has_snv_data` war bisher „Analyse existiert“ (billig). Je Analyse ist das immer wahr; sinnvoll ist daher „mindestens eine SNV-Zeile“, was eine Zählung je Analyse braucht.

### Decided

- Story umgebaut (Titel, Ziel, Abschlusskriterien, Zusammenfassung, Spec) auf Analysenliste und gezieltes Laden; Auftrag des Projektinhabers.
- Die Patientenlisten-Prüfung entfällt.

### Open

- Alle Punkte aus dem Kopf; Empfehlungen stehen in der Spec.
- `TASK-007` und `TASK-047`: Vorschlag an den Projektinhaber, beide als durch `STORY-008` ersetzt zurückzuweisen, mit Hinweis in deren Notizen.
