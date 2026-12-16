# TASK-045 — Spec

Stand 2026-11-27 (umgesetzt). Der Weg zu den Entscheidungen steht in den Notizen von `TASK-045`.

## Was und warum

Die DB ist patientenzentriert („Patient hat Variante X mit Annotationen XYZ“), Filter und Tabelle brauchen eine variantenzentrierte Sicht („Variante X hat Annotationen XYZ und liegt bei Patient … so vor“). Eine Zeile der Tabelle (`STORY-009`) ist eine Variante mit ihren allgemeinen Annotationen (einmal je Variante) und den patientenspezifischen je Patient. Dafür ordnet das Laden jede Annotation als allgemein oder spezifisch ein. Spezifische Werte dürfen nie zwischen Patienten vermischt werden (`STORY-011`).

## Entscheidungen

### Einordnung

- Spezifisch sind die Annotationsnamen, die in der Konfiguration stehen (zum Beispiel `zygosity`, Lesetiefe, `t_*`/`n_*`-Counts); alles andere ist allgemein. So lassen sich beide Teile ändern, ohne den Code zu ändern. Die Liste nennt Namen oder Muster; `*` ist der einzige Platzhalter, ein Muster trifft immer den ganzen Namen. Die fachliche Wahl liegt beim Nutzer; die Konfiguration erklärt die Anwendung in einem Kommentar (JSON kennt keine Kommentare, Form im Plan, ohne dass der unbekannte Schlüssel eine Warnung auslöst).
- Die Liste ist ein **Pflichteintrag** der Plugin-Konfiguration. Der Eintrag muss vorhanden sein, darf aber leer sein. Fehlt er, ist das ein Konfigurationsfehler beim initialen Einlesen; ist er leer, gibt es eine Warnung. Grund für den Pflichteintrag: Ohne Liste wäre die Zygosität allgemein, und die Werte der Patienten würden vermischt.

### Konfiguration (wo der Eintrag hinkommt)

- Datei: `VariantFilter.VariantFilter.config.json` im Plugin-Verzeichnis, gelesen beim Laden des Plugins durch `Application/settings.rs` (Port `SettingsFileSource`, Adapter `Adapters/Settings.rs`).
- Vorlage: `docs/techdocs/VariantFilter.config.example.json`; Beschreibung: `docs/techdocs/configuration.md`.
- Neu dort ein Abschnitt, `"annotations": { "patient_specific": ["zygosity", …] }`. Heute sind alle Schlüssel optional, und eine fehlende Datei ist kein Fehler; das gilt für die übrigen Schlüssel weiter. Für diesen Eintrag ändert sich das: Die Vorlage und `configuration.md` nennen ihn als Pflicht, und das Fehlen wird als Fehler gemeldet, ein leerer Eintrag als Warnung.
- Der Fehler tritt beim initialen Einlesen der Konfiguration auf (Entscheidung). Im Plan zu klären: Form der Meldung (R-ERR-1, R-ERR-4 für die Warnung bei leerer Liste) Eine Umgebungsvariable gibt es nicht; der Eintrag kommt nur aus der Datei.

### Lookups (nur Ids, beim Laden gebaut, R-CACHE-4)

- Der Rohcache bleibt unverändert (`SnvRawData`, `VariantMap`). Jede Annotation liegt dort einmal (`annotations: id -> Datensatz`); die DB hält jedes Paar (Name, Wert) genau einmal, der Upload verlinkt statt zu kopieren.
- Neu: `general_of: variant_id -> [annotation_id]`, die allgemeinen Ids aller ersten Vorkommen der Variante über alle geladenen Patienten (Vereinigung, ohne Doppel).
- Neu: `specific_of: (patient_id, variant_id) -> [annotation_id]`, die spezifischen Ids des ersten Vorkommens dieses Patienten.
- Eine Zeile liest `general_of[v]`, je Patient `specific_of[(p, v)]`, danach `annotations[id]`; keine Iteration über Patienten, kein Index nötig.
- Je Patient und Variante zählt das erste Vorkommen, bis `STORY-004` (mehrere Caller); dann braucht `specific_of` eine Aufteilung je Caller.
- Die Filter-Engine wird von `annotations_of` (je Vorkommen) auf die neuen Maps umgestellt; Rückwärtskompatibilität ist nicht nötig, `annotations_of` entfällt, wenn es niemand mehr braucht.

### Abweichungen und Datenfehler

- Zwei verschiedene Werte desselben **patientenspezifischen** Namens am selben Vorkommen sind ein Datenfehler: Ladefehler an die UI, es werden keine Daten ausgeliefert. Allgemeine Annotationen dürfen an einem Vorkommen mehrere Werte haben (Entscheidung 2026-11-27: `sequence_ontology` trägt mehrere Konsequenz-Terme, die Filter-Engine nutzt das) (wie `TASK-046`, derselbe Ladefehlerpfad; `TASK-046` kommt zuerst).
- Haben Patienten für eine allgemeine Annotation verschiedene Wertemengen (je Patient die Menge der Werte eines Namens; ein Patient ohne die Annotation zählt nicht), zeigt die Zeile alle Werte. Es geht genau eine Sammelwarnung nach dem Laden an die UI (nicht je Variante). Ursache sind meist verschiedene Pipeline- oder Tool-Versionen. Im Plan zu klären: der genaue Inhalt (Anzahl, Beispiel-Ids). `SnvLoadWarning` (`Domain/SnvLoad.rs`) ist heute je Patient; Ladewarnungen landen seit `TASK-038` auch im Teilcache `state`. Ein neuer Warnungsschlüssel braucht eine Begründung (R-ERR-4).
- Annotationen haben in der DB keine eigene Version; sie ergibt sich nur aus Pipeline und Tool des Vorkommens. Pipeline- und Tool-Version werden nicht mitgelesen.

## Heutiger Code (Fakten)

- `Domain/Lookups.rs::SnvLookups`: `carried: patient -> [(variant, erstes Vorkommen)]`, `annotations_of: occurrence -> [annotation_id]`, `annotation_names` (Stand vor der Umsetzung; `annotations_of` ist durch `general_of`/`specific_of`/`key_of` ersetzt).
- `Application/table_view/columns.rs::annotation` und die Filter („first value“) nehmen bei mehreren Werten gleichen Namens still den ersten nach Id.
- `Domain/Annotation.rs`: typisiert bekannte Namen, kennt keinen Unterschied allgemein/spezifisch.

## Randbedingungen

R-CACHE-1, R-CACHE-4, R-CACHE-5, R-CONC-1, R-ERR-1, R-ERR-4 (neue Fehler- und Warnungsschlüssel begründen), R-SEC-2.

## Nicht hier

- CNV: `genes` hat legitim mehrere Werte gleichen Namens; die Datenfehler-Regel gilt nur für SNVs (Hinweis in `EPIC-002`).
- DB-Modelländerungen (Pipeline-Bezug an Annotationen u. a.) gehören zum Upload-Repo.

## Betroffene Dateien (erwartet)

`Application/settings.rs`, `Domain/Lookups.rs`, `Domain/Annotation.rs`, `Domain/Error.rs`, `Application/load.rs`, `docs/techdocs/VariantFilter.config.example.json`, `docs/techdocs/configuration.md`, Tests.

## Abnahme

Die Abschlusskriterien von `TASK-045`.
