# TASK-017 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Projektinhaber entscheidet über das Fehlerkonzept (gemeinsames Fehler-Enum, Ort, Art der Übersetzung nach HTTP) und über die Änderung von R-ERR-1; danach Umsetzungsplan mit Tests zuerst.
- Open:
  - Gemeinsames Fehler-Enum für das Modul statt je Use Case ein Enum; Wunsch des Projektinhabers, Empfehlung inzwischen dafür (2026-11-13)
  - Ort des Enums: Domain (Wunsch Projektinhaber) oder Fachfehler in Domain und technische Ursachen in Application (2026-11-13)
  - Wo wird der Status festgelegt: am Enum-Eintrag selbst (als Fehlerart, nicht als HTTP-Zahl) mit einer einzigen Übersetzung in Api, oder weiter je Bereich in Api (2026-11-13)
  - R-ERR-1 umformulieren (braucht Freigabe des Projektinhabers) (2026-11-13)
  - Enum in TASK-017 umsetzen oder als eigener Folge-Task; TASK-017 dann nur 403-Korrektur (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar und damit ein vierter Fall (2026-11-13)
- Decided:
  - Umfang: alle drei Stellen (/filterSnvData, /getSnvCache, Veröffentlichen des Filterergebnisses) werden auf 403 umgestellt (2026-11-13)
  - Ein gemeinsamer Code variant_filter_owner_mismatch für alle Stellen (2026-11-13)
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag und sonst nicht verfolgt würde (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Fehlerkonzept: gemeinsames Enum und Ort der Übersetzung (006856c60daa)

## 2026-11-13 — Fehlerkonzept: gemeinsames Enum und Ort der Übersetzung

### Discussed

- Befund Duplikate: OwnerMismatch steht in vier Enums (SnvCacheError, SnvCacheAccessError, SnvLoadError, FilteredCacheError), Poisoned und CapacityExceeded in beiden Cache-Enums. Ein reiner 403-Helper in Api (erste Empfehlung) löst das nicht; Empfehlung zurückgezogen.
- Ursache des Fehlers: Je Bereich gibt es in Api einen von Hand geschriebenen Übersetzer (load_error, cache_error, filtered_cache_error) mit Pauschalzweig; in filter_snv_data steht der Vergleich direkt im Handler. Dieselbe Ursache bekommt deshalb je Endpunkt 403 oder 500.
- Vorschlag Projektinhaber: ein gemeinsames Enum mit allen Fehleroptionen des Moduls, in Domain. Wer einen Fehler erzeugt, wählt den vorhandenen Eintrag; Api gibt den Eintrag weiter. Ziel: gleiche Ursache, gleiche Ausgabe; keine neuen Definitionen für vorhandene Fehler. Geteilt werden sollen die Optionen, nicht die Behandlung.
- Einwände der KI: (1) Funktionen können formal Fehler liefern, die bei ihnen nie vorkommen; (2) das Enum kann zur Sammelstelle werden; (3) technische Ursachen (Sperre kaputt, Speicher voll) gehören nicht in Domain; (4) einheitliche Ausgabe entsteht nur, wenn auch die Übersetzung nach HTTP an genau einer Stelle steht. Bewertung: (1) und (2) beherrschbar; R-ERR-1 ist im Teil „je Use Case ein eigenes Enum“ strenger als nötig, wichtig ist nur, dass Application kein HTTP kennt.
- Zwischenvorschlag der KI (vom Projektinhaber nicht übernommen): nur die geteilte Ursache als ein CacheError für beide Stores, Use-Case-Enums betten ihn ein.
- Frage Projektinhaber: Wozu die nachgelagerte Übersetzung in Api, wenn der Erzeuger den Eintrag wählt? Antwort der KI: Der Eintrag muss an einer Stelle zu Status, Code und Text werden. Vorschlag: Jeder Eintrag trägt seine Fehlerart (z. B. ungültige Anfrage, kein Zugriff, nicht gefunden, vorübergehend nicht verfügbar, intern) und seinen Code; Api übersetzt nur noch die wenigen Fehlerarten in Statuszahlen, einmal für das ganze Modul. So entscheidet der Erzeuger über die Art, ohne HTTP oder SDK-Typen zu kennen.

### Decided

- Noch nichts; Entscheidung des Projektinhabers steht aus.

### Open

- Siehe Kopf: Enum ja/nein, Ort, Art der Übersetzung, R-ERR-1, Zuschnitt TASK-017 oder Folge-Task.
