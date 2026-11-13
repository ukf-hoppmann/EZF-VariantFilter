# TASK-017 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Umsetzungsplan mit Tests zuerst erstellen und dem Projektinhaber vorlegen (kleiner Api-Helper für 403 owner mismatch, kein gemeinsames Fehler-Enum).
- Open:
  - Gemeinsamer Helper in Api statt Enum: Bestätigung des Projektinhabers steht aus (2026-11-13)
- Decided:
  - Umfang: alle drei Stellen (/filterSnvData, /getSnvCache, Veröffentlichen des Filterergebnisses) werden auf 403 umgestellt (2026-11-13)
  - Ein gemeinsamer Code variant_filter_owner_mismatch für alle Stellen (2026-11-13)
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag und sonst nicht verfolgt würde (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Entscheidung Umfang und Fehlercode (564d64300b8b)

## 2026-11-13 — Entscheidung Umfang und Fehlercode

### Discussed

- Frage des Projektinhabers, ob ein gemeinsamer Fehler (Enum oder Helper) für das Modul sinnvoll ist. Ein gemeinsames Enum widerspricht R-ERR-1 (jeder Use Case hat sein eigenes Fehler-Enum; Application kennt kein HTTP) und die Fehlerarten sind zu verschieden. Ein kleiner Helper in Api, der nur die 403-Antwort baut, vermeidet die Vervielfachung der vier Stellen.

### Decided

- Alle drei Stellen werden umgestellt. Ein gemeinsamer Code variant_filter_owner_mismatch.

### Open

- Helper in Api statt Enum: Empfehlung, Bestätigung steht aus.
