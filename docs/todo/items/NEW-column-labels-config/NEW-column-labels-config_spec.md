# NEW-column-labels-config — Spec: Anzeigenamen über die Konfiguration

Stand: 2026-12-14. Grundlage: Notizen von `STORY-012`.

## Was und warum

`GET /getSnvColumns` liefert als `label` den `annotation_name` der DB (Entscheidung 2026-12-14). Lesbarere Namen (etwa „Gen“ statt `hugo_symbol`) sollen später über die Konfiguration zugeordnet werden können, ohne Codeänderung. Nicht erforderlich für `STORY-012`.

## Festzulegen

- Ort und Form in der Konfiguration (Vorschlag: eine Tabelle `annotations.labels` mit DB-Name → Anzeigename, neben `annotations.patient_specific`).
- Gilt die Zuordnung auch für Variantenfelder?
- Meldung beim Einlesen der Einstellungen für doppelte Einträge und Namen, die im geladenen Bestand nicht vorkommen (letzteres eher beim Laden als Hinweis).

## Betroffen

- `src/Application/settings.rs`, Bau der Spaltendefinition aus `NEW-snv-columns`.
- `docs/techdocs/configuration.md`; Tests unter `tests/`.
