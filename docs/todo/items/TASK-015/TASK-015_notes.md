# TASK-015 — Domain/ in Entities/ überführen

## State

- Goal/Status: Offen; Entscheidung und Rahmenbedingungen aus TASK-014 übernommen, Codebefund erhoben.
- Next step: Umsetzungsplan erstellen und dem Projektinhaber vorlegen, inkl. Lösung für den Namenskonflikt ImpactSeverity.
- Open:
  - Namenskonflikt ImpactSeverity (Domain/derived.rs vs. Entities/SnvFilter.rs) auflösen (2026-11-12)
  - Zielaufteilung der sechs Domain-Dateien in Entities (eigene Dateien oder Untermodul) (2026-11-12)
- Decided:
  - Zielbild nur Entities/, wie ProcessTracker und PatientMaster (2026-11-12)
  - Bis zur Überführung gilt R-LAYER-3: Domain wie Entities behandeln, kein neuer Code in Domain (2026-11-12)
- References: TASK-014 (Notizen 2026-11-12, Themen Grundsatz/Domain und Thema 1); docs/development/architecture.md R-LAYER-1, R-LAYER-3; tests/implementation/unit/architecture_rules.rs; docs/EZF-Backend_core_rules/DOMAIN_PLUGIN_COOKBOOK.md

State confirmed after entry 2026-11-12 — Übernahme aus TASK-014 und Codebefund (7ca33b3a12fa)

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
