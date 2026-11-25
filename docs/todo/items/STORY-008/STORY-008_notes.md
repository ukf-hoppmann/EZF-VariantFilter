# STORY-008 — Vor dem Laden prüfen, ob Patienten Variantendaten haben

## State

- Goal/Status: Aus der Anfrage der Oberfläche vorbereitet; Code geprüft, noch nicht besprochen. (2026-11-25)
- Next step: Bedeutung von `has_snv_data`, Listengröße und Fehler bei einem Datenbankfehler entscheiden. (2026-11-25)
- Open:
  - `has_snv_data` = „mindestens eine Analyse“ (empfohlen) oder „mindestens eine SNV“ (2026-11-25)
  - Höchstzahl der Liste (die Oberfläche sendet bis etwa 20) (2026-11-25)
  - Fehler bei einem fehlgeschlagenen Datenbanklesen: `LoadFailed` wiederverwenden (Meldung sagt „konnte nicht geladen werden“) oder neuer Eintrag mit eigener Meldung (R-ERR-4) (2026-11-25)
  - Endpunktname (2026-11-25)
- Decided:
  - Nur lesend, kein Cache wird geändert (2026-11-25)
  - Bis das Backend liefert, lädt die Oberfläche ohne Prüfung (2026-11-25)
- References: Spec STORY-008_spec.md; `/loadSnvData` in `docs/development/interfaces/snv-load.md`

State confirmed after entry 2026-11-25 — Anfrage der Oberfläche und Codeprüfung (8afde23748d0)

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
