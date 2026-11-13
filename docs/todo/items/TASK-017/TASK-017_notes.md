# TASK-017 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Projektinhaber entscheidet über das Fehlerkonzept (gemeinsames Fehler-Enum, Ort, Art der Übersetzung nach HTTP) und über die Änderung von R-ERR-1; danach Umsetzungsplan mit Tests zuerst.
- Open:
  - Ort des Enums: Domain (Wunsch Projektinhaber) oder Fachfehler in Domain und technische Ursachen in Application (2026-11-13)
  - Schlüssel fein (je Ursache, z. B. „Cache gehört anderem Benutzer“) oder grob (je Art, z. B. „kein Zugriff“); Empfehlung fein (2026-11-13)
  - R-ERR-1 umformulieren (braucht Freigabe des Projektinhabers) (2026-11-13)
  - Enum in TASK-017 umsetzen oder als eigener Folge-Task; TASK-017 dann nur 403-Korrektur (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar und damit ein vierter Fall (2026-11-13)
- Decided:
  - Fehlerkonzept: ein gemeinsames Enum als Schlüssel; der Erzeuger wählt den Schlüssel, Api hält genau eine Tabelle Schlüssel → Status, Code, Text; nur Api kennt Status und Code (2026-11-13)
  - Umfang: alle drei Stellen (/filterSnvData, /getSnvCache, Veröffentlichen des Filterergebnisses) werden auf 403 umgestellt (2026-11-13)
  - Ein gemeinsamer Code variant_filter_owner_mismatch für alle Stellen (2026-11-13)
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag und sonst nicht verfolgt würde (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Fehlerkonzept: Schlüssel im Enum, Tabelle in Api (d718931e28fc)

## 2026-11-13 — Fehlerkonzept: Schlüssel im Enum, Tabelle in Api

### Discussed

- Projektinhaber: Der Host (Core) liegt außerhalb des Scopes und wird akzeptiert; innerhalb des Plugins regeln wir es selbst. Vorstellung: Fehler → Schlüssel aus dem Enum → Api schlägt zum Schlüssel den festen Wert nach (Status, Code, Text) und gibt ihn zurück. Nur der Schlüssel ist dem Erzeuger bekannt, nur Api kennt Status und Code.
- KI: Das ist dasselbe wie eine Übersetzung in Api, aber einmal für das ganze Modul statt je Bereich; die Zwischenstufe „Fehlerart“ aus dem vorigen Eintrag entfällt. Die Tabelle darf keinen Pauschalzweig haben, damit jeder neue Schlüssel einen Wert bekommen muss.
- Hinweise der KI: Schlüssel fein je Ursache statt grob je Art, sonst werden Texte und Codes zu ungenau; vorhandene Codes aus docs/techdocs/interfaces.md als Werte beibehalten, sonst ändert sich der API-Vertrag; manche Fehler tragen eine Detailangabe (z. B. welche Einstellung ungültig ist), die der Schlüssel mitführen können muss, ohne Patienten- oder Variantendaten (R-SEC-2).

### Decided

- Konzept wie im Kopf: gemeinsames Enum als Schlüssel, eine Tabelle in Api.

### Open

- Feinheit der Schlüssel; Ort des Enums; R-ERR-1; Zuschnitt TASK-017 oder Folge-Task.
