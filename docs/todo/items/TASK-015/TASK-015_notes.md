# TASK-015 — Domain/ in Entities/ überführen

## State

- Goal/Status: Abgeschlossen, vom Projektinhaber am 2026-11-13 bestätigt: ein einziges src/Domain/, src/Entities/ existiert nicht mehr; Goal und Completion criteria sind vom Projektinhaber am 2026-11-13 in der neuen Fassung freigegeben.
- Next step: Keiner; Release als Patch 0.9.97.
- Open: Keine.
- Decided:
  - Ein einziger Ordner Domain/ für Datentypen (Structs, Enums, auch Request-/Response- und Filtertypen) und die Logik, die sie erzeugt, prüft und umwandelt; Entities nur noch als Begriff (2026-11-13)
  - Domain/ importiert nichts Internes; Application, Api, Adapters dürfen es nutzen (R-LAYER-1) (2026-11-13)
  - R-LAYER-3 (neu): Modell- und Regeldateien in Domain/ nutzen die Vertragstypen SnvFilter und SnvLoad nicht; durch den Architekturtest geprüft (2026-11-13)
  - ImpactSeverity ist ein einziger Typ in Domain/Annotation.rs (reine Datenstruktur für die Interpretation der Varianten); Rangfolge über severity_rank() in Derived.rs, kein Ord (2026-11-13)
  - Öffentlicher Pfad VariantFilter::Entities entfällt, VariantFilter::Domain ist wieder da, kein Übergangs-Reexport (2026-11-13)
- References: TASK-014 (Notizen 2026-11-12); docs/development/architecture.md R-LAYER-1/3; docs/EZF-Backend_core_rules/DOMAIN_PLUGIN_COOKBOOK.md Abschnitt 2; tests/implementation/unit/architecture_rules.rs; docs/techdocs/architecture.md

State confirmed after entry 2026-11-13 — Abschluss (eb578ad24828)

## 2026-11-12 — Übernahme aus TASK-014 und Codebefund

### Discussed

- Herkunft (TASK-014): VariantFilter ist das einzige Plugin mit Domain/ und Entities/; ProcessTracker und PatientMaster haben nur Entities/. Optionen waren: beide behalten (Domain intern, Entities Wire-Contract), angleichen, oder zuerst im Backend klären. Der Projektinhaber entschied: angleichen, Zielbild nur Entities/. Grund: einheitliche Plugin-Struktur im Backend.
- Übergangsregel R-LAYER-3 in docs/development/architecture.md: Domain gilt wie Entities (darf nichts Internes importieren; Application, Api, Adapters dürfen es nutzen), kein neuer Code in Domain; die Regel wird nach dieser Überführung entfernt (mit Freigabe des Projektinhabers).
- Codebefund: src/Domain/ hat sechs Dateien (annotation, derived, mod, moi, raw_data, variant_map), src/Entities/ drei (SnvFilter, SnvLoad, mod). Domain wird genutzt von Application (cache, filtered_cache, load, filter_engine/{mod,simple,complex,custom,trim}), lib.rs und den Tests tests/filter/*, tests/process_tracker_redesign.rs, tests/snv_cache.rs, tests/snv_raw_data.rs über den öffentlichen Pfad VariantFilter::Domain.
- Namenskonflikt: ImpactSeverity existiert in Domain (derived.rs) und in Entities (SnvFilter.rs, Wire-Contract); filter_engine/simple.rs bildet das eine auf das andere ab. Beim Zusammenführen muss einer umbenannt oder in ein Untermodul gelegt werden.
- Mitzuändern bei der Umsetzung: allowed()-Tabelle und MODULES in tests/implementation/unit/architecture_rules.rs (Domain entfernen), R-LAYER-3 und Tabelle in docs/development/architecture.md, docs/techdocs/architecture.md (Komponententabelle, Entscheidungen), README.md/README_DE.md (Source structure).
- pub mod Domain ist öffentlich; Abnehmer außerhalb des Repos sind nicht bekannt (das Backend bindet VariantFilter nur als Plugin ein). Bei Unsicherheit vorher fragen, ob ein Übergangs-Reexport nötig ist.

### Decided

- Siehe State; neu entschieden wurde hier nichts.

### Open

- Namenskonflikt ImpactSeverity und Zielaufteilung der Dateien.

## 2026-11-12 — Zielaufteilung, ImpactSeverity, Umsetzung

### Discussed

- Zielaufteilung: eigene PascalCase-Dateien in Entities/ (Variante A) statt Untermodul Entities::Domain (B, hält den Namen Domain am Leben).
- ImpactSeverity: Zunächst A (Domain-Typ umbenennen) oder B (zusammenführen) vorgeschlagen. Der Projektinhaber merkte an, dass beide dieselben vier Tags (HIGH/MED/LOW/MODIFIER) sind und die Reihenfolge nur eine Hilfsgröße ist. Historie: beide entstanden im selben Commit 31a6e5f (2026-08-20); der Grund für die Dopplung war die damalige Regel „Domain importiert nichts aus Entities“, die mit dieser Überführung entfällt.
- Variante C: ein Typ (Wire-Typ), Rang über severity_rank() in Derived.rs statt Ord, damit die Variantenreihenfolge im veröffentlichten Schema unverändert bleibt.
- Der Datei-/Modulname VariantMap.rs kollidierte mit dem Typ VariantMap im selben Namensraum; das Modul heißt deshalb Dataset.

### Decided

- Variante A für die Aufteilung; Modul variant_map heißt Dataset (Namenskollision mit Typ VariantMap).
- Variante C für ImpactSeverity: nur der Wire-Typ bleibt, map_domain_severity entfällt. Grund: gleiche Semantik, kein Schichtgrund mehr, kleinere Änderung als Umbenennung.
- Kein Übergangs-Reexport pub mod Domain (keine bekannten externen Abnehmer); Antwort „ja C“ des Projektinhabers.
- Umgesetzt: src/Domain/ entfernt, Importe auf Entities umgestellt, architecture_rules.rs ohne Domain, README/README_DE/techdocs angepasst. cargo test: gleiche Testzahlen wie vor der Änderung, alle grün.

### Open

- Freigabe des Projektinhabers, R-LAYER-3 aus docs/development/architecture.md zu entfernen.

## 2026-11-12 — Abschluss

### Discussed

- Der Projektinhaber gab die Entfernung von R-LAYER-3 frei und bestätigte TASK-015 als abgeschlossen; danach wird der Zweig nach main gemergt.

### Decided

- R-LAYER-3 aus docs/development/architecture.md entfernt; TASK-015 Completed (Resolution: Bestätigung durch den Projektinhaber).

### Open

- Open from 2026-11-12 (Freigabe zum Entfernen von R-LAYER-3) resolved: freigegeben.

## 2026-11-13 — Rückkehr zu Domain/: Wiedereröffnung

### Discussed

- Anlass: Der Projektinhaber fragte, ob Domain und Entities wirklich dasselbe sind und ob die Zusammenführung einen Fehler war. Befund: In der alten Domain/ lagen Daten und Logik zusammen (RawData.rs: Structs und validate(); Moi.rs: Typen und Regelfunktionen; Dataset.rs: SnvDataset und try_from_raw_data()). Die alten Entities/ waren ein getrennter Satz reiner Request-, Response- und Filtertypen ohne Logik, kein innerer Ring der Domain.
- Cookbook (DOMAIN_PLUGIN_COOKBOOK, Abschnitt 2): Ordner Api, Application, Domain („business types and rules“), Adapters, Support; die genauen Ordner hängen vom Fachgebiet ab; die einzige Abhängigkeitsregel: von Endpunkt-/Adaptercode zu Application und Domain, nie von der Fachlogik zu Rocket, ApplicationConfig oder DB-Treiber. Entities kommt dort nicht vor. Die Schwester-Plugins (ProcessTracker, PatientMaster) haben Entities und kein Domain, aber kaum Fachlogik; VariantFilter hat allein in Moi, RawData und Derived rund 1200 Zeilen Fachlogik.
- Eigene Fehleinschätzung in dieser Aufgabe: Die Aussage „Der Grund für die Trennung entfällt, weil Entities Entities importieren darf“ war zu kurz. Die Trennung sollte verhindern, dass die Fachlogik vom Vertrag abhängt; durch die Vereinheitlichung von ImpactSeverity hängt Derived.rs (Logik) von SnvFilter.rs ab, ohne dass der Architekturtest es meldet.
- Optionen: (1) ein Entities beibehalten mit innerer Richtungsregel Modell darf Vertrag nicht importieren; (2) Domain/ als getrennten Ordner wiederherstellen; (3) so lassen. Der Projektinhaber bevorzugt ein einziges Domain/ (Cookbook-Name, in der Literatur der gängige Name für den Kern): Daten und die Logik, die sie erzeugt, prüft und umwandelt, gehören zusammen; Entities ist ein Begriff für Structs und Enums, kein Ordner. Eine Trennung in zwei Ringe (Typen innen, Logik außen) arbeitet in Rust gegen die impl-Blöcke und wird nicht verfolgt.
- Request-/Response- und Filtertypen: Application nutzt sie direkt (load.rs, Filterengine); LoadSnvDataRequest und SnvLoadResponse können deshalb nicht in Api liegen. Sie liegen mit in Domain/. Risiko: Änderungen am REST-Format ziehen sich in die Fachregeln; abgefangen durch die Absprache, dass Moi und Derived keine Request-/Response-Typen kennen.

### Decided

- Open from 2026-11-12 (Rolle von Domain) resolved: Zielbild ist ein einziges Domain/ statt Entities/. Grund: gleicher Name wie im Cookbook, Daten und Logik gehören zusammen. Entities als Ordner wird entfernt.
- TASK-015 wird mit Freigabe des Projektinhabers wieder geöffnet (archive.md -> TODO.md, Status In progress).
- Die Zusammenführung aus dem Release v0.9.96 bleibt wirksam; der Rückweg ist ein Umbenennen von Ordner und Importen, die Struktur bleibt.

### Open

- Neue Fassung von Goal und Completion criteria: Goal: Datentypen und die Regeln, die sie erzeugen, prüfen und umwandeln, liegen in einem einzigen Ordner src/Domain/ wie im Cookbook; src/Entities/ existiert nicht mehr. Completion criteria: src/Entities/ existiert nicht mehr; alle Importe zeigen auf Domain; cargo test und der Architekturtest laufen grün; architecture.md, Techdocs und README nennen Domain statt Entities (mit Freigabe des Projektinhabers); der öffentliche Pfad VariantFilter::Entities ist geprüft, Abnehmer bzw. Doku angepasst.
- ImpactSeverity: Fragen des Projektinhabers (Datentyp, gehört er nicht einfach zu den Entities?) beantwortet; Platzierung noch offen.

## 2026-11-13 — Freigabe und Umsetzung

### Discussed

- Der Projektinhaber gab die neue Fassung von Goal und Completion criteria und die Anpassung von architecture.md frei und beauftragte Planung und Umsetzung in einem Zug; den Ort von ImpactSeverity überließ er mir (reine Datenstruktur für die Interpretation der Varianten).
- ImpactSeverity: Die Fragen „ist das nicht eine Entity, ein Datentyp?“ bestätigt; das Problem bestand nur durch die Zweiteilung (Logik in Derived.rs nutzte einen Typ aus der Vertragsdatei SnvFilter.rs). Platz: Annotation.rs, weil dort die Typen für die Interpretation der Annotationen liegen (Zygosity, AnnotationKind); Derived.rs und SnvFilter.rs verwenden ihn von dort.
- Plan (Abschnitte, jeweils mit grünem cargo test): 1. Rename Entities -> Domain (Ordner, Importe, Kommentare, Architekturtest-Tabelle); 2. ImpactSeverity nach Annotation.rs; 3. R-LAYER-3 als Regel und Test (Test ändert sich nicht rückwirkend: er prüft, dass Modelldateien SnvFilter/SnvLoad nicht nutzen); 4. architecture.md, Techdocs, README; 5. Integration.
- Verifikation: cargo test mit denselben Testzahlen wie vorher plus dem neuen Architekturtest; der neue Test wurde mit einer absichtlichen Verletzung in Moi.rs rot gesehen und danach zurückgenommen.

### Decided

- Open from 2026-11-13 (Freigabe Goal/Criteria) resolved: freigegeben; der Titel des Tasks wurde auf „Fachmodell in einem einzigen Domain/ bündeln“ angepasst.
- Open from 2026-11-13 (Freigabe architecture.md) resolved: freigegeben und umgesetzt (Tabelle: Zeile Domain, neue Regel R-LAYER-3).
- Open from 2026-11-13 (Ort von ImpactSeverity) resolved: Domain/Annotation.rs.
- Status Awaiting confirmation; Completed setzt der Projektinhaber.

### Open

- Bestätigung des Projektinhabers.

## 2026-11-13 — Abschluss

### Discussed

- Der Projektinhaber bestätigte den Task und beauftragte Release (Patch) und Merge.

### Decided

- TASK-015 Completed; Release als Patch 0.9.97.

### Open

- Open from 2026-11-13 (Bestätigung des Projektinhabers) resolved: bestätigt.
