# TASK-017 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Projektinhaber gibt den Zuschnitt (neue Story mit drei Tasks, TASK-017 als erster Task neu gefasst) und den neuen Text von R-ERR-1 frei; danach Items anlegen, Regel ändern, Umsetzungsplan für den ersten Task.
- Open:
  - Freigabe Zuschnitt: Story „Einheitliche Fehler“ unter EPIC-001 mit drei Tasks; TASK-017 wird erster Task mit geändertem Ziel (2026-11-13)
  - Freigabe des neuen Wortlauts von R-ERR-1 samt Übergangsklausel (2026-11-13)
  - Detailfehler (FilterSettingsError, SnvModelError): eigene Schlüssel je Detail oder ein Schlüssel mit Detailangabe (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar (2026-11-13)
- Decided:
  - Fehlerkonzept: ein gemeinsames Enum als Schlüssel; der Erzeuger wählt den Schlüssel, Api hält genau eine Tabelle Schlüssel → Status, Code, Text; nur Api kennt Status und Code (2026-11-13)
  - Schlüssel fein je Ursache (2026-11-13)
  - Ort: alles in Domain an einem Ort; Aufteilen dort erlaubt, falls das Enum zu groß wird (2026-11-13)
  - Die 403-Korrektur wird nicht einzeln umgesetzt, sondern durch das Enum abgelöst (2026-11-13)
  - R-ERR-1 wird angepasst; Wortlaut zur Freigabe vorgelegt (2026-11-13)
  - Umfang: alle drei Stellen werden auf 403 umgestellt, gemeinsamer Code variant_filter_owner_mismatch (2026-11-13)
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Entscheidungen Ort, Feinheit, Zuschnitt (d1bb5a68a19d)

## 2026-11-13 — Entscheidungen Ort, Feinheit, Zuschnitt

### Discussed

- Größe erhoben: 9 Fehler-Enums mit rund 45 Varianten in Domain und Application, rund 145 Verwendungen in src, 20 Stellen in Api, die eine Fehlerantwort bauen, dazu Tests und docs/techdocs/interfaces.md. Für einen Task zu breit; Vorschlag der KI: Story unter EPIC-001 mit drei Tasks (1. Enum, Tabelle und Cache-/Owner-Fehler inklusive 403, das ist TASK-017 neu gefasst; 2. Ladefehler; 3. Filterfehler, alte Übersetzer entfernen, Architekturtest, Doku).
- Zwischenstand während der Story: alte und neue Fehler bestehen nebeneinander; jeder Task endet baubar mit grünen Tests. R-ERR-1 bekommt dafür eine Übergangsklausel.

### Decided

- Schlüssel fein je Ursache. Alles in Domain an einem Ort. 403 nicht einzeln, sondern über das Enum. R-ERR-1 anpassen.

### Open

- Freigaben Zuschnitt und Regeltext; Behandlung der Detailfehler.
