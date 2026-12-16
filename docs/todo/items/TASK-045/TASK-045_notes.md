# TASK-045 — Beim Laden festlegen, welche Annotationen patientenspezifisch sind

## State

- Goal/Status: Umgesetzt und getestet (Branch `Development`), wartet auf Bestätigung des Projektinhabers. Alle Abschlusskriterien erfüllt; Datenfehler nur für patientenspezifische Namen. (2026-11-27)
- Next step: Projektinhaber bestätigt oder verlangt Änderungen; danach Version bei der Zusammenführung (SemVer, voraussichtlich 0.13.0). (2026-11-27)
- Open:
  - Keine (2026-11-27)
- Decided:
  - Abhängigkeit: `TASK-046` (2026-11-27)
  - Die `VariantMap` bildet die patientenzentrierten DB-Daten variantenzentriert ab: Variante X hat Annotationen XYZ und liegt bei Patient … so vor (2026-11-26)
  - Spezifisch sind die in der Konfiguration genannten Annotationsnamen (z. B. Zygosität, Lesetiefe); alles andere ist allgemein, so ändern sich beide Teile ohne Codeänderung (2026-11-26)
  - Die Liste der spezifischen Annotationen ist ein Pflichteintrag in `VariantFilter.VariantFilter.config.json` (Details siehe unten, 2026-11-27) (2026-11-26)
  - Je Variante ein Satz allgemeiner Annotationen; spezifische Annotationen bleiben je Patient getrennt (2026-11-26)
  - Der Rohcache (`SnvRawData`, `VariantMap`) bleibt unverändert; neu sind nur Lookup-Maps aus Ids, beim Laden gebaut (R-CACHE-4) (2026-11-26)
  - Lookups: `general_of: variant_id -> [annotation_id]` (Vereinigung der ersten Vorkommen über alle geladenen Patienten, nicht vom Index) und `specific_of: (patient_id, variant_id) -> [annotation_id]`; Datensätze aus `annotations` (2026-11-26)
  - Bei abweichenden allgemeinen Werten verschiedener Patienten zeigt die Zeile alle Werte, plus Warnung an die UI; kein Ladefehler (2026-11-26)
  - Zwei verschiedene Werte gleichen Namens an einem Vorkommen sind ein Datenfehler nur bei patientenspezifischen Namen: Ladefehler an die UI, keine Daten; allgemeine Namen dürfen mehrere Werte haben (2026-11-27, ersetzt die Entscheidung vom 2026-11-26)
  - Annotationen haben in der DB keine eigene Version; Pipeline- und Tool-Version werden nicht mitgelesen (2026-11-26)
  - Der Upload verlinkt gemeinsame Werte (`annotations` eindeutig über Name und Wert), kopiert nicht (2026-11-26)
  - Liste der spezifischen Annotationen: ausgeschriebene Namen oder Muster mit `*` als einzigem Platzhalter; die fachliche Wahl liegt beim Nutzer; die Konfiguration erklärt die Anwendung in einem Kommentar (2026-11-27)
  - Schlüssel `annotations.patient_specific` (Abschnitt plus snake_case wie die übrigen); keine Umgebungsvariable, nur die Datei (2026-11-27)
  - Der Eintrag muss in `VariantFilter.VariantFilter.config.json` vorhanden sein, darf aber leer sein: leer gibt eine Warnung, fehlend ist ein Konfigurationsfehler beim initialen Einlesen (2026-11-27)
  - Abweichende allgemeine Werte zwischen Patienten: eine Sammelwarnung nach dem Laden, nicht je Variante (2026-11-27)
  - Die Filter-Engine wird von `annotations_of` auf die neuen Maps umgestellt; keine Rückwärtskompatibilität (2026-11-27)
  - Fehlender Eintrag `annotations.patient_specific`: Fehlerlog beim Start; das Plugin lädt, beantwortet aber alle Endpunkte mit einem Konfigurationsfehler (neuer Eintrag im gemeinsamen Fehler-Enum, eigener Code), solange der Eintrag fehlt. Kein neues Antwortfeld `issues`; dauerhaft sichtbar macht es die UI am Code (2026-11-27)
  - Leere Liste: Warnung ins Log und als Eintrag in `warnings` der Ladeantwort (und damit im Teilcache `state`); bei `state` ohne Daten erscheint sie erst nach dem ersten Laden (2026-11-27)
  - `SnvLoadWarning.patient_id` wird optional (Sammelwarnung und Konfigurationswarnung gehören keinem Patienten) (2026-11-27)
  - Abweichung allgemeiner Werte zwischen Patienten: verglichen werden je Patient die Wertemengen eines Namens; ein Patient ohne die Annotation zählt nicht (2026-11-27)
- References: Spec TASK-045_spec.md; EPIC-002 (CNV-Hinweis); STORY-004 (mehrere Caller); TASK-046; TASK-047; STORY-011 (Notizen, Spec); STORY-009 (Notizen, Spec); TASK-041 (Einträge 2026-11-26); TASK-033

State confirmed after entry 2026-11-27 — Umsetzung; Datenfehler nur für spezifische Namen (6a17c873ac26)





## 2026-11-26 — Übernahme aus der Besprechung zu STORY-009

### Discussed

- Herkunft: Bei der ungefilterten Tabelle (`STORY-009`, `TASK-041`) schlug der Projektinhaber vor, je Variante nur die relevanten Daten zu liefern: `{Variante (chr/pos/ref/alt), {allgemeine Annotationen (OMIM, gnomAD, OncoKB)}, {patient1: {spezifische Annotationen (Lesetiefe, Zygosität)}}, {patient2: {…}}}`. Das spart Duplikate und vereinfacht den Lookup.
- Idee der `VariantMap` (Projektinhaber): Die DB ist patientenzentriert („Patient hat Variante X mit Annotationen XYZ“), das Filtern braucht variantenzentriert („Variante X hat Annotationen XYZ und liegt bei Patient … so vor“).
- Erkennen allgemein/spezifisch: Der Code kennt den Unterschied heute nicht (`Domain/Annotation.rs` typisiert nur bekannte Namen). Optionen: (a) Liste in der Konfiguration; (b) aus den Daten ableiten (dieselbe Annotations-Id an Vorkommen mehrerer Patienten = allgemein), versagt bei einem einzelnen Patienten. Entscheidung des Projektinhabers: nur die spezifischen werden in der Konfiguration genannt, alles andere ist allgemein.
- „Allgemein vom Index“ (Projektinhaber) reicht nicht ganz: Ungefiltert gibt es nicht immer einen Index, und eine Variante kann nur beim Vater vorkommen. Daher vom ersten Patienten, der die Variante trägt.
- Cache: Die Rohdaten halten jede Annotation nur einmal (das Lade-SQL liest `annotations` mit `DISTINCT` je Id). Verlinkt die DB einen gemeinsamen Datensatz, spart die neue Struktur nur in der Antwort; kopiert der Upload je Analyse, auch beim Zusammenführen. Projektinhaber: Der Rohcache bleibt; entscheidend ist nur, dass die spezifischen Annotationen je Patient getrennt bleiben.
- Risiko „ein Satz je Variante“: Haben zwei Patienten für eine allgemeine Annotation verschiedene Werte (etwa andere gnomAD-Version), würde der Unterschied verdeckt. Als Abschlusskriterium 3 aufgenommen.
- Mehrere Werte gleichen Namens (Frage des Projektinhabers: „Was, wenn man zwei Annotationen ‚OMIM‘ hat?“): In der DB ist jede Annotation ein eigener Datensatz (`annotations.id`, Name, Wert); ein Vorkommen verlinkt über `annotation_maps` beliebig viele, also auch zwei mit Namen `OMIM` und verschiedenen Werten. Das ist kein Konflikt der Ids, beide sind sicher unterscheidbar. Es ist aber dieselbe Spalte: Tabelle (`table_view/columns.rs::annotation`) und Filter („first value“, `filter_engine/filter.rs`) nehmen heute still den ersten Wert nach Annotations-Id; da die Ids zufällige GUIDs sind, ist auch das faktisch zufällig, und die anderen Werte sind unsichtbar. Empfehlung: alle Werte einer Spalte als Liste liefern; ein Tabellenfilter trifft, wenn ein Wert passt; für Sortierung eine feste Regel (etwa der kleinste Wert). Für spezifische Annotationen wie Zygosität wären zwei Werte an einem Vorkommen ein Datenfehler.
- Spaltenschlüssel (in `TASK-041`): Gruppe (`variant`/`general`/`specific`) + Patienten-UUID bei `specific` + Annotationsname aus der DB; die UI legt nur die Anzeige fest.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.

## 2026-11-26 — Zwei Werte gleichen Namens sind ein Datenfehler; Versionen

### Discussed

- Projektinhaber: Auch bei allgemeinen Annotationen wären zwei verschiedene Werte für eine Annotation an einem Vorkommen ein Datenfehler, nicht nur bei spezifischen. Möglich sind nur verschiedene Annotationsversionen (z. B. Stand 2022 und Stand 2024); dann steht an jeder Annotation ihre Version, zumindest die DB enthält sie.
- Faktenlage (Claude): Das Lade-SQL liest aus `annotations` nur `id`, `annotation_name`, `annotation_value` und Zeitstempel; eine Version wird nicht gelesen. Wo die Version in der DB steht (eigene Spalte, Teil des Namens, eigene Tabelle), ist zu prüfen (lokale AI). Mit der Version ist eine Annotation durch Name und Version bestimmt; zwei Stände sind dann zwei Spalten, kein Konflikt.
- Damit entfällt die Empfehlung „alle Werte als Liste“ vom selben Tag.
- Hinweis (Claude): Manche Quellen liefern fachlich mehrere Einträge, etwa mehrere OMIM-Phänotypen für ein Gen. Ob die DB so etwas als mehrere Datensätze gleichen Namens oder als einen Wert speichert, klärt dieselbe Prüfung; nur im ersten Fall würde die Fehlerregel echte Daten treffen.

### Decided

- Zwei verschiedene Werte gleichen Namens (und gleicher Version) an einem Vorkommen sind ein Datenfehler, für allgemeine wie für spezifische Annotationen (Projektinhaber).
- Verschiedene Stände einer Annotation werden über ihre Version unterschieden (Projektinhaber).

### Open

- Wo die DB die Version einer Annotation hält und wie das Laden sie liest.
- Wie der Datenfehler gemeldet wird (Vorschlag: wie bei der geteilten Analyse ein Ladefehler an die UI ohne Daten).
- Ob eine Quelle fachlich mehrere Einträge gleichen Namens speichert (etwa OMIM).

## 2026-11-26 — Wo die Version einer Annotation steht

### Discussed

- Analyse der lokalen AI (Upload-Repo, Code): Annotationen haben keine eigene Version. `annotations` ist ein gemeinsames Werteverzeichnis, eindeutig über (`annotation_name`, `annotation_value`); ein Eintrag wie `hgvs_p = p.G364S` existiert einmal und wird von allen Vorkommen mitbenutzt. Damit ist auch die frühere Frage „kopiert oder verlinkt der Upload“ beantwortet: verlinkt.
- Die Version steckt nur am Vorkommen: `analysis_specific_variants.tool_id` → `tools` (`tool_name`, `tool_version`) und `analysis_id` → `analyses.pipeline_id` → `pipelines` (`pipeline_name`, `pipeline_version`). Welche VEP-, Ensembl- oder ClinVar-Version eine Annotation erzeugt hat, steht höchstens im freien JSON `pipeline_metadata`/`tool_metadata`. `pipe_tool_maps` taugt nicht zur Zuordnung; maßgeblich ist `analyses.pipeline_id`.
- Wie verschiedene Werte entstehen: (1) andere Pipeline- oder Tool-Version (v1 `transcript=NM_A`, v2 `NM_B`); (2) mehrere Caller in einer Analyse, je Caller ein eigenes Vorkommen mit eigenen Annotationen (`STORY-004`); (3) eine Pipeline ändert sich ohne neue Versionsnummer, die Änderung ist unsichtbar; (4) patientenbezogene (`zygosity`, `t_*`/`n_*`) und variantenbezogene Werte (`hugo_symbol`, `transcript`, `hgvs_c`, `hgvs_p`, `is_hotspot` …) liegen gemischt am Vorkommen, die variantenbezogenen also je Vorkommen redundant.
- `genes` (CNV) wird als mehrere Zeilen gleichen Namens gespeichert; für SNV ohne Belang, für `EPIC-002` zu merken.
- Prüfabfragen für den echten Bestand (Pipeline-/Tool-Versionen mit Anzahl Vorkommen; Varianten mit abweichenden variantenbezogenen Annotationen, aufgeschlüsselt nach Pipeline-Versionen und Tools) liegen in der Antwort der lokalen AI vom 2026-11-26; auf der Dev-DB ohne Daten.
- Folgen für diesen Task (Claude):
  - Die Entscheidung „verschiedene Stände über die Version unterscheiden“ trägt die DB nur über das Vorkommen. Das Laden muss dafür `pipelines` und `tools` mitlesen; heute liest das Lade-SQL weder Pipeline noch Tool-Version.
  - Innerhalb eines Vorkommens sind zwei Werte gleichen Namens weiterhin ein Datenfehler (Entscheidung von heute bleibt).
  - Zwischen Patienten ist ein abweichender allgemeiner Wert kein Datenfehler, sobald ihre geladenen Analysen verschiedene Pipeline- oder Tool-Versionen haben; bei gleicher Version wäre er einer. Weil je Patient eine eigene Analyse gewählt wird (`TASK-047`: die neueste), können Index und Eltern verschiedene Pipeline-Versionen haben.
  - Optionen für „ein Satz allgemeiner Annotationen je Variante“: (a) vom ersten Patienten nehmen und abweichende Werte als Warnung melden; (b) bei abweichender Version die allgemeinen Werte je Patient zeigen statt einmal; (c) Laden ablehnen, wenn die geladenen Patienten verschiedene Pipeline-Versionen haben. Empfehlung: (a) mit Pipeline- und Tool-Version je Patient in der Antwort, damit Abweichungen erklärbar sind; (c) wäre für Trios mit Nachanalyse zu streng.

### Decided

- Annotationen haben in der DB keine eigene Version; die Version eines Werts ergibt sich aus Pipeline und Tool seines Vorkommens (Fakt, Analyse der lokalen AI).

### Open

- Umgang mit abweichenden allgemeinen Werten zwischen Patienten (Optionen a–c, Empfehlung a).
- Ob Pipeline- und Tool-Version beim Laden mitgelesen und je Patient geliefert werden (empfohlen: ja).

## 2026-11-26 — Allgemeine Annotationen vom Index, Warnung bei Abweichung

### Discussed

- Projektinhaber: Allgemeine Annotationen werden immer vom Index genommen. Die anderen Patienten sind dafür nicht relevant, weil die allgemeinen Annotationen ohnehin gleich sein müssen. Weicht ein Wert ab, geht ein Warnhinweis an die UI; dann kann man den Fall lösen, falls er wirklich auftritt. Das entspricht Option (a), mit dem Index statt des ersten Trägers.
- Hinweis (Claude): Der Index ist in den Filtersettings festgelegt (`FilterSettings`: genau ein kanonischer Index-Patient). In der Quelle `loaded` gibt es keine Settings und damit keinen Index. Außerdem kann eine Variante nur bei einem Elternteil vorkommen; dann hat der Index keine Annotationen dafür. Vorschlag: In `loaded` gilt der erste Patient der Ladeanfrage als Index (die Reihenfolge der Anfrage bleibt im Lade-SQL erhalten, `ordinal`); trägt der Index die Variante nicht, kommen die allgemeinen Annotationen vom nächsten Patienten, der sie trägt.
- Prüfabfragen der lokalen AI für den echten Bestand (Dev-DB ohne Daten), hier festgehalten, damit sie nicht verloren gehen:

```sql
-- Welche Pipeline-/Tool-Versionen gibt es, mit wie vielen Vorkommen?
SELECT p.pipeline_name, p.pipeline_version, t.tool_name, t.tool_version, COUNT(*) AS occurrences
FROM analysis_specific_variants asv
JOIN analyses a  ON a.id = asv.analysis_id
JOIN pipelines p ON p.id = a.pipeline_id
JOIN tools t     ON t.id = asv.tool_id
GROUP BY p.pipeline_name, p.pipeline_version, t.tool_name, t.tool_version;

-- Varianten mit abweichenden variantenbezogenen Annotationen (über alle Versionen)
SELECT asv.variant_id, ann.annotation_name,
       COUNT(DISTINCT ann.annotation_value) AS distinct_values,
       COUNT(DISTINCT p.pipeline_version)   AS pipeline_versions,
       COUNT(DISTINCT asv.tool_id)          AS tools
FROM analysis_specific_variants asv
JOIN annotation_maps am ON am.analysis_specific_variant_id = asv.id
JOIN annotations ann    ON ann.id = am.annotation_id
JOIN analyses a         ON a.id = asv.analysis_id
JOIN pipelines p        ON p.id = a.pipeline_id
WHERE ann.annotation_name IN ('hugo_symbol','ensembl_id','transcript','hgnc_id','hgvs_c','hgvs_p',
                              'sequence_ontology','is_hotspot','is_oncogene','is_tumorsuppressor','localization')
GROUP BY asv.variant_id, ann.annotation_name
HAVING COUNT(DISTINCT ann.annotation_value) > 1;
```

  Lesart: `pipeline_versions` > 1 heißt Abweichung durch Versionswechsel; `pipeline_versions` = 1 und `tools` > 1 heißt verschiedene Caller; beides 1 heißt fehlende Versionierung (Pipeline geändert ohne neue Versionsnummer).
- Mögliche Modelländerungen in der DB (nicht in diesem Repo, nur notiert): Pipeline- bzw. Tool-Bezug an den Annotationen; variantenbezogene Annotationen je (`variant_id`, `pipeline_id`) einmal statt je Vorkommen; Versionen der Annotationsquellen strukturiert statt in freiem JSON.

### Decided

- Allgemeine Annotationen kommen vom Index; die Werte anderer Patienten werden dafür nicht genutzt (Projektinhaber).
- Weicht ein allgemeiner Wert eines anderen Patienten vom Index ab, geht eine Warnung an die UI; es ist kein Ladefehler (Projektinhaber).

### Open

- Wer in der Quelle `loaded` der Index ist, und woher die allgemeinen Annotationen kommen, wenn der Index die Variante nicht trägt (Vorschlag: erster Patient der Ladeanfrage; sonst der nächste Träger).

## 2026-11-26 — Allgemeine Annotationen über eine eigene Lookup-Map statt über den Index

### Discussed

- Projektinhaber revidiert „allgemeine Annotationen vom Index“: Den Index gibt es erst beim Filtern; geladen wird jeder ausgewählte Patient in den Rohcache.
- Frage des Projektinhabers: Liegt eine Annotation, die bei drei Patienten vorkommt, im Rohcache nur einmal? Antwort (Claude, aus dem Code): Ja. `SnvRawData.annotations` ist `HashMap<Uuid, AnnotationRecord>`; das Lade-SQL liest `annotations` mit `DISTINCT` je Id, und die DB hält jedes Paar (Name, Wert) genau einmal (Analyse der lokalen AI). Die Patienten unterscheiden sich nur über `annotation_maps` (Vorkommen → Annotations-Id); daraus baut `SnvLookups` heute `annotations_of: occurrence_id -> [annotation_id]`.
- Vorschlag des Projektinhabers: eine eigene Lookup-Map für die allgemeinen Annotationen, nicht über einen Patienten; etwa „Patient X: [variantIds], {variantId: Annotation}“.
- Einschätzung (Claude): Das passt und braucht keinen Index.
  - Der erste Teil existiert schon: `carried: patient_id -> [(variant_id, erstes Vorkommen)]`.
  - Neu als Lookup-Daten des SNV-Eintrags (R-CACHE-4, beim Laden vor `publish` gebaut, nur Ids): `general_of: variant_id -> [annotation_id]`, die Vereinigung der allgemeinen Annotations-Ids aller ersten Vorkommen dieser Variante über alle geladenen Patienten. Weil (Name, Wert) in der DB eindeutig ist, ergibt eine Annotation, die bei drei Patienten vorkommt, genau eine Id in der Liste.
  - Spezifische Annotationen bleiben am Vorkommen des jeweiligen Patienten (`annotations_of`, gefiltert auf die spezifischen Namen); daraus wird `{patient: {spezifisch}}`.
  - Abweichungen erkennt die Map von selbst: Stehen in `general_of` einer Variante zwei Ids mit demselben Namen, haben Patienten verschiedene Werte (gleicher Name, anderer Wert = andere Id). Kommen beide Ids vom selben Vorkommen, ist es der Datenfehler von heute; kommen sie von verschiedenen Patienten, ist es die Warnung an die UI.
  - Der Rohcache bleibt unverändert; es kommt nur eine Id-Map hinzu, eine Liste je Variante mit wenigen UUIDs.
- Offen ist, was die Zeile bei einer Abweichung zwischen Patienten zeigt. Optionen: (a) alle Werte (die Zelle hat dann mehrere Werte) plus Warnung; (b) den Wert des ersten Patienten der Ladeanfrage plus Warnung. Empfehlung: (a), weil nichts still gewählt wird und die Warnung zeigt, wo nachzusehen ist.

### Decided

- „Allgemeine Annotationen vom Index“ ist zurückgenommen (Projektinhaber).
- Allgemeine Annotationen kommen über eine eigene Lookup-Map je Variante (`general_of: variant_id -> [annotation_id]`), unabhängig vom Index; Abweichungen zwischen Patienten gehen weiter als Warnung an die UI (Projektinhaber, Ausgestaltung aus dem Vorschlag).

### Open

- Was die Zeile bei abweichenden allgemeinen Werten zeigt (Empfehlung: alle Werte plus Warnung).

## 2026-11-26 — Lookup für spezifische Annotationen je (Patient, Variante); Anzeige bei Abweichung

### Discussed

- Projektinhaber fragt, ob „spezifische Annotationen bleiben am Vorkommen“ sinnvoll ist. Seine Idee: die Annotationen von den Patienten abkoppeln. Jeder Patient hat `patient -> variant -> [annotationIds]`, die konkrete Annotation steht in der Annotations-Map (`id -> Datensatz`). So liest der Rohcache genauso über Ids wie die anderen Caches. Ziel: Lookups im Rohcache mit möglichst wenigen Iterationen. Seine Sorge: Sonst müsste der Filter über die Patienten gehen (Annotation bei Patient X suchen, wenn nicht vorhanden bei Patient Y).
- Einschätzung (Claude):
  - Die Datensätze sind schon abgekoppelt: Jede Annotation liegt einmal in `SnvRawData.annotations` (`id -> Datensatz`). Abzukoppeln ist nur der Lookup-Weg.
  - Heute: Patient → Variante → erstes Vorkommen (`carried`) → `annotations_of[Vorkommen]` → Ids → Datensatz. Das sind Hash-Zugriffe, keine Iteration, aber ein Umweg über das Vorkommen.
  - Die Iteration über Patienten, die der Projektinhaber befürchtet, entsteht nicht: Allgemeine Annotationen kommen aus `general_of[Variante]` (kein Patient nötig); spezifische will man immer für einen bestimmten Patienten.
  - Vorschlag: zwei Lookup-Maps des SNV-Eintrags, beim Laden gebaut (R-CACHE-4, nur Ids): `general_of: variant_id -> [annotation_id]` und `specific_of: (patient_id, variant_id) -> [annotation_id]` (nur die spezifischen Ids des ersten Vorkommens). Eine Zeile liest dann `general_of[v]` und je Patient `specific_of[(p, v)]`, danach `annotations[id]`; zwei Hash-Zugriffe plus der Datensatz, ohne Umweg über das Vorkommen. Das ist die Idee des Projektinhabers mit dem Schlüssel (Patient, Variante).
  - Grenze: Der Schlüssel (Patient, Variante) setzt „ein Vorkommen je Patient und Variante“ voraus (gilt bis `STORY-004`). Mit mehreren Callern bräuchte `specific_of` später die Aufteilung je Caller.
  - `annotations_of` (je Vorkommen) bleibt vorerst für die Filter-Engine; ob sie auf die neuen Maps umgestellt wird, ist eine Frage für die Umsetzung.
- Anzeige bei abweichenden allgemeinen Werten: Projektinhaber wählt Option (a).

### Decided

- Lookup für spezifische Annotationen: `specific_of: (patient_id, variant_id) -> [annotation_id]`, beim Laden gebaut, ohne Umweg über das Vorkommen; zusammen mit `general_of: variant_id -> [annotation_id]`; Datensätze aus `annotations` (Projektinhaber, Ausgestaltung aus dem Vorschlag).
- Weichen allgemeine Werte zwischen Patienten ab, zeigt die Zeile alle Werte, und eine Warnung geht an die UI (Projektinhaber, Option a).

### Open

- Ob die Filter-Engine von `annotations_of` auf die neuen Maps umgestellt wird (Umsetzungsfrage).

## 2026-11-26 — Datenfehler als Ladefehler; keine Pipeline- und Tool-Version

### Discussed

- Meldung des Datenfehlers „zwei Werte gleichen Namens an einem Vorkommen“: Projektinhaber nimmt den Vorschlag an, ein Ladefehler ohne Daten wie bei der geteilten Analyse (`TASK-046`).
- Pipeline- und Tool-Version beim Laden mitlesen: Projektinhaber lehnt ab.
- CNV: `genes` hat mehrere Werte gleichen Namens; als Info in `EPIC-002` vermerkt, damit die SNV-Regel dort nicht ungeprüft übernommen wird.
- Leerer oder fehlender Konfigurationseintrag (Empfehlung Claude): Ein Pflichteintrag; fehlt er oder ist er leer, meldet das Plugin beim Lesen der Konfiguration einen Fehler. Grund: Ohne Liste wäre die Zygosität allgemein, und die Werte der Patienten würden vermischt (laut `STORY-011` ein gravierender fachlicher Fehler). Eine eingebaute Standardliste wäre die Alternative, widerspricht aber „ohne Codeänderung“.

### Decided

- Zwei Werte gleichen Namens an einem Vorkommen = Ladefehler an die UI, keine Daten (Projektinhaber).
- Pipeline- und Tool-Version werden nicht mitgelesen (Projektinhaber).

### Open

- Leerer oder fehlender Konfigurationseintrag (Empfehlung: Pflichteintrag, sonst Konfigurationsfehler).

## 2026-11-26 — Pflichteintrag in der Konfiguration; Spec geschrieben

### Discussed

- Projektinhaber: Die Liste der spezifischen Annotationen wird ein Pflichteintrag; dort eintragen, wo die Konfiguration entsteht.
- Fakten: Die Konfiguration ist `VariantFilter.VariantFilter.config.json` im Plugin-Verzeichnis, gelesen beim Laden des Plugins in `Application/settings.rs` (Port `SettingsFileSource`, Adapter `Adapters/Settings.rs`); Vorlage `docs/techdocs/VariantFilter.config.example.json`, Beschreibung `docs/techdocs/configuration.md`. Heute sind alle Schlüssel optional und eine fehlende Datei ist kein Fehler.
- Die Besprechung ist abgeschlossen; die Spec ist geschrieben. Zeitpunkt und Form des Konfigurationsfehlers sowie eine Umgebungsvariable dafür entscheidet der Umsetzungsplan.

### Decided

- Pflichteintrag in `VariantFilter.VariantFilter.config.json`; fehlt er oder ist er leer, ist das ein Konfigurationsfehler (Projektinhaber).

### Open

- Für den Plan: Zeitpunkt und Form des Konfigurationsfehlers, Umgebungsvariable, Umstellung der Filter-Engine.

## 2026-11-27 — Vollständigkeit geprüft, Kopf bereinigt

### Discussed

- Abgleich mit den Notizen von `STORY-009` und `TASK-041` sowie mit dem Code. Ziel, Kriterien und Spec decken die Entscheidungen ab. Zwei Dinge sind nicht übertragen und stehen jetzt unter `Open`:
  - Die Spec nennt `t_*`/`n_*`-Counts als spezifische Annotationen, sagt aber nicht, ob die Liste Muster kennt oder nur ausgeschriebene Namen.
  - Die Warnung bei abweichenden allgemeinen Werten: `SnvLoadWarning` (`Domain/SnvLoad.rs`) trägt heute eine `patient_id`, `TemporaryAnalysisAutoSelection` und `NoAnalysisFound` sind je Patient. Eine Abweichung entsteht je Variante und könnte tausendfach vorkommen; seit `TASK-038` landen Ladewarnungen auch im Teilcache `state`. Wie die Warnung geformt ist, entscheidet der Plan.
- Der Kopf enthielt überholte oder doppelte Entscheidungen („gleiche Version“, „Stände über ihre Version“, die Lookup-Map zweimal); sie sind bereinigt. Die Entscheidung „Pipeline- und Tool-Version werden nicht mitgelesen“ vom 2026-11-26 gilt.
- Der Hinweis „nach `TASK-038`“ im Kopf war überholt: `TASK-038` ist erledigt.

### Decided

- Keine neuen Entscheidungen.

### Open

- Muster in der Liste und Form der Warnung (siehe Kopf).

## 2026-11-27 — Abhängigkeit von TASK-046; zwei Lücken zur Besprechung beim Umsetzen

### Discussed

- Der Projektinhaber setzt die Abhängigkeit: `TASK-045` hängt von `TASK-046` ab (gleicher Ladefehlerpfad, eindeutige Zuordnung Vorkommen–Patient). `TASK-042` hängt über `TASK-045` ohnehin mittelbar davon ab und bleibt unverändert.
- Die zwei Lücken (Muster in der Liste der spezifischen Annotationen; Form der Warnung bei abweichenden allgemeinen Werten, siehe Eintrag „Vollständigkeit geprüft“) werden beim Umsetzen besprochen, nicht jetzt.

### Decided

- Abhängigkeit von `TASK-046` (Projektinhaber).

### Open

- Lücke 1 und Lücke 2 beim Umsetzen (siehe Kopf).

## 2026-11-27 — Antworten zu den vier Lücken

### Discussed

- Muster in der Liste: Projektinhaber entscheidet für ausgeschriebene Namen; die Spec nannte `t_*`/`n_*` nur als Beispiel für Gruppen von Namen, jeder Name wird einzeln aufgeführt.
- Leere Liste: Der Eintrag muss existieren, darf aber leer sein; leer erzeugt eine Warnung, ein fehlender Eintrag ist ein Konfigurationsfehler beim initialen Einlesen. Das ändert die Empfehlung vom 2026-11-26 („leer = Fehler“) und damit Abschlusskriterium 1.
- Warnung bei abweichenden allgemeinen Werten: eine Sammelwarnung nach dem Laden, damit nicht je Variante eine Warnung entsteht.
- Filter-Engine: wird auf die neuen Maps umgestellt; Rückwärtskompatibilität ist nicht nötig, `annotations_of` kann also entfallen, wenn nichts anderes es braucht.

### Decided

- Nur ausgeschriebene Namen (Projektinhaber).
- Eintrag Pflicht, leer erlaubt mit Warnung, fehlend = Konfigurationsfehler beim initialen Einlesen (Projektinhaber).
- Eine Sammelwarnung nach dem Laden (Projektinhaber).
- Filter-Engine auf die neuen Maps umstellen, keine Rückwärtskompatibilität (Projektinhaber).

### Open

- Für den Plan: Umgebungsvariable, Abschnittsname, Form der Konfigurationswarnung (Siehe Kopf).

## 2026-11-27 — Muster mit Platzhalter, Schlüsselname, keine Umgebungsvariable

### Discussed

- Muster: Aufwand gering (kleine Vergleichsfunktion, Prüfung beim Einlesen, Tests). Risiko: ein zu breites Muster macht still eine allgemeine Annotation spezifisch. Projektinhaber: Die fachliche Wahl ist Sache des Nutzers; dafür muss die Konfiguration die Anwendung erklären.
- Umgebungsvariable: nein, nur die Datei.
- Schlüssel: passend zu den übrigen (Abschnitt plus snake_case): `annotations.patient_specific`.
- Fakten zur Meldung (Claude): Konfigurationswarnungen entstehen in `ResolvedSettings::resolve` und gehen heute nur ins Log; das Einlesen kann heute nicht fehlschlagen. Die Sammelwarnung entsteht in `publish_loaded` nach dem Bau der Lookups; `SnvLoadWarning.patient_id` ist heute Pflicht.

### Decided

- Muster erlaubt; `*` ist der einzige Platzhalter; der Nutzer verantwortet die Fachlichkeit; ein Kommentar in der Konfiguration erklärt die Anwendung (Projektinhaber).
- Schlüssel `annotations.patient_specific`; keine Umgebungsvariable (Projektinhaber).

### Open

- Fehlender Eintrag: Plugin lädt nicht oder jedes Laden bricht ab; leere Liste nur im Log oder auch an die UI; `patient_id` optional (Siehe Kopf).

## 2026-11-27 — Fehler statt neues Feld; Plan vorgelegt

### Discussed

- Ein dauerhafter Hinweis an die UI: Im Plugin gibt es dafür keinen Mechanismus; Endpunkte liefern 200 mit Daten oder einen `PluginEndpointError` (R-API-3). `state` beantwortet „was hält meine Sitzung?“ und hat bei `none` keine Warnungen. Vorschlag `issues` mit `severity` wurde verworfen; der Projektinhaber schlug vor, den Fehler zu nutzen.
- Der Fehler kommt bei allen Endpunkten, solange der Eintrag fehlt; die Warnung bei leerer Liste erst nach dem ersten Laden. Beides bestätigt.

### Decided

- Siehe Kopf (Fehler statt Feld; Warnung bei leerer Liste; optionale `patient_id`).

### Open

- Freigabe des Umsetzungsplans.

## 2026-11-27 — Umsetzung; Datenfehler nur für spezifische Namen

### Discussed

- Beim Umsetzen (§3) brach die Regel „zwei Werte gleichen Namens an einem Vorkommen = Datenfehler“ bestehende Daten: `sequence_ontology` trägt mehrere Konsequenz-Terme je Vorkommen, die Filter-Engine nutzt das (schwerster Impact), Tests belegen es. Optionen: (a) Regel nur für spezifische Namen; (b) zweite Konfigurationsliste mehrwertiger Namen; (c) feste Ausnahme im Code. Empfehlung (a); der Projektinhaber wählte (a).
- Folge für die Warnung: Verglichen werden je Patient die Wertemengen eines Namens, nicht einzelne Werte; sonst würde `sequence_ontology` mit zwei Termen als Abweichung gelten.
- Umgesetzt: `PatientSpecificNames` (Muster mit `*`), Pflichteintrag `annotations.patient_specific` mit Fehler `ConfigurationInvalid` (500, `variant_filter_configuration_invalid`) an allen Endpunkten, `general_of`/`specific_of`/`key_of` in `SnvLookups` statt `annotations_of`, `SnvModelError::AmbiguousAnnotation`, `patient_id` der Ladewarnung optional, neue Warnungscodes `GENERAL_ANNOTATION_MISMATCH` und `PATIENT_SPECIFIC_ANNOTATIONS_EMPTY`, Vorlage mit `_comment`, Doku.
- Die Tests, die die Zygosität prüfen, nutzen `zygosity`, `t_*`, `n_*` und einige einwertige Testnamen als spezifisch; `custom_label` und `sequence_ontology` bleiben allgemein.

### Decided

- Datenfehler nur für spezifische Namen (Projektinhaber, Option a).
- Warnung vergleicht Wertemengen je Patient.

### Open

- Bestätigung durch den Projektinhaber.
