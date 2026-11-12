# TASK-015 — Domain/ in Entities/ überführen

## State

- Goal/Status: Abgeschlossen; Domain/ ist in Entities/ überführt, R-LAYER-3 entfernt, vom Projektinhaber am 2026-11-12 bestätigt.
- Next step: Keiner.
- Open: Keine.
- Decided:
  - Zielbild nur Entities/, wie ProcessTracker und PatientMaster (2026-11-12)
  - Domain-Dateien werden eigene PascalCase-Dateien in Entities/ (Annotation, Derived, Moi, RawData, Dataset) (2026-11-12)
  - ImpactSeverity gibt es nur einmal, den Wire-Typ in Entities/SnvFilter.rs; Rangfolge über severity_rank() in Derived.rs, kein Ord (2026-11-12)
  - Kein Übergangs-Reexport pub mod Domain (2026-11-12)
  - R-LAYER-3 aus docs/development/architecture.md entfernt, mit Freigabe des Projektinhabers (2026-11-12)
- References: TASK-014 (Notizen 2026-11-12); docs/development/architecture.md; tests/implementation/unit/architecture_rules.rs; docs/techdocs/architecture.md

State confirmed after entry 2026-11-12 — Abschluss (beabec09cae8)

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
