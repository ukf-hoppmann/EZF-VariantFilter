# NEW-specific-annotations — Beim Laden festlegen, welche Annotationen patientenspezifisch sind

## State

- Goal/Status: Angelegt aus der Besprechung zu `STORY-009`/`TASK-041`; Grundsätze entschieden (Konfigurationsliste für spezifische Annotationen, Rest allgemein, Rohcache bleibt; zwei Werte gleichen Namens = Datenfehler). (2026-11-26)
- Next step: Mit der lokalen AI prüfen, wo die DB die Version einer Annotation hält und ob eine Quelle mehrere Einträge gleichen Namens speichert; dann die Meldung des Datenfehlers entscheiden. (2026-11-26)
- Open:
  - Wo die Version einer Annotation in der DB steht und wie das Laden sie liest (heute nur Name und Wert) (2026-11-26)
  - Meldung des Datenfehlers „zwei Werte gleichen Namens“; Vorschlag: Ladefehler ohne Daten wie bei der geteilten Analyse (2026-11-26)
  - Ob eine Quelle fachlich mehrere Einträge gleichen Namens speichert (etwa OMIM) (2026-11-26)
  - Verhalten bei fehlendem oder leerem Konfigurationseintrag (2026-11-26)
  - Ob der Upload allgemeine Annotationen je Analyse kopiert oder verlinkt (ändert nur die Ersparnis) (2026-11-26)
- Decided:
  - Die `VariantMap` bildet die patientenzentrierten DB-Daten variantenzentriert ab: Variante X hat Annotationen XYZ und liegt bei Patient … so vor (2026-11-26)
  - Spezifisch sind die in der Konfiguration genannten Annotationsnamen (z. B. Zygosität, Lesetiefe); alles andere ist allgemein, so ändern sich beide Teile ohne Codeänderung (2026-11-26)
  - Je Variante ein Satz allgemeiner Annotationen; spezifische Annotationen bleiben je Patient getrennt (2026-11-26)
  - Der Rohcache (`SnvRawData`, `VariantMap`, `SnvLookups`) bleibt unverändert (2026-11-26)
  - Allgemeine Annotationen kommen vom ersten Patienten, der die Variante trägt, nicht fest vom Index (2026-11-26)
  - Zwei verschiedene Werte gleichen Namens und gleicher Version an einem Vorkommen sind ein Datenfehler, allgemein wie spezifisch (2026-11-26)
  - Verschiedene Stände einer Annotation werden über ihre Version unterschieden (2026-11-26)
- References: STORY-011 (Notizen, Spec); STORY-009 (Notizen, Spec); TASK-041 (Einträge 2026-11-26); TASK-033

State confirmed after entry 2026-11-26 — Zwei Werte gleichen Namens sind ein Datenfehler; Versionen (8148129685af)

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
