# NEW-specific-annotations — Beim Laden festlegen, welche Annotationen patientenspezifisch sind

## State

- Goal/Status: Angelegt aus der Besprechung zu `STORY-009`/`TASK-041`; Grundsätze entschieden (Konfigurationsliste für spezifische Annotationen, Rest allgemein, Rohcache bleibt). (2026-11-26)
- Next step: Umgang mit mehreren Werten gleichen Namens an einem Vorkommen und mit abweichenden allgemeinen Werten zwischen Patienten entscheiden. (2026-11-26)
- Open:
  - Mehrere Annotationen gleichen Namens an einem Vorkommen (z. B. zwei OMIM-Einträge): heute gewinnt still der erste nach Annotations-Id, die anderen sind unsichtbar; Empfehlung: alle Werte als Liste, ein Tabellenfilter trifft, wenn ein Wert passt (2026-11-26)
  - Abweichende Werte einer allgemeinen Annotation zwischen Patienten (z. B. zwei gnomAD-Versionen) (2026-11-26)
  - Verhalten bei fehlendem oder leerem Konfigurationseintrag (2026-11-26)
  - Ob der Upload allgemeine Annotationen je Analyse kopiert oder verlinkt (Prüfung mit der lokalen AI im Upload-Repo); ändert nichts an der Entscheidung, nur an der Ersparnis (2026-11-26)
- Decided:
  - Die `VariantMap` bildet die patientenzentrierten DB-Daten variantenzentriert ab: Variante X hat Annotationen XYZ und liegt bei Patient … so vor (2026-11-26)
  - Spezifisch sind die in der Konfiguration genannten Annotationsnamen (z. B. Zygosität, Lesetiefe); alles andere ist allgemein, so ändern sich beide Teile ohne Codeänderung (2026-11-26)
  - Je Variante ein Satz allgemeiner Annotationen; spezifische Annotationen bleiben je Patient getrennt (2026-11-26)
  - Der Rohcache (`SnvRawData`, `VariantMap`, `SnvLookups`) bleibt unverändert (2026-11-26)
  - Allgemeine Annotationen kommen vom ersten Patienten, der die Variante trägt, nicht fest vom Index (2026-11-26)
- References: STORY-011 (Notizen, Spec); STORY-009 (Notizen, Spec); TASK-041 (Einträge 2026-11-26); TASK-033

State confirmed after entry 2026-11-26 — Übernahme aus der Besprechung zu STORY-009 (bf011a3daa95)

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
