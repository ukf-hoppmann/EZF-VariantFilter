# TASK-017 — Owner-Mismatch der Caches mit Status 403 melden

## State

- Goal/Status: Offen; Befund aus TASK-014 erfasst, Umfang (drei Stellen) im Code erhoben, noch nicht umgesetzt.
- Next step: Projektinhaber gibt den Zuschnitt (neue Story mit drei Tasks, TASK-017 als erster Task neu gefasst) und den neuen Text von R-ERR-1 frei; danach Items anlegen, Regel ändern, Umsetzungsplan für den ersten Task.
- Open:
  - Freigabe Zuschnitt: Story „Einheitliche Fehler“ unter EPIC-001 mit drei Tasks; TASK-017 wird erster Task mit geändertem Ziel (2026-11-13)
  - Freigabe des neuen Wortlauts von R-ERR-1 samt Übergangsklausel (2026-11-13)
  - Freigabe der Zusatzregel zum Gruppieren ähnlicher Fehler und der Pflichtlektüre des Fehlerkonzepts (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar (2026-11-13)
- Decided:
  - Detailfehler (FilterSettingsError, SnvModelError): Variante A, je ein Schlüssel mit Detailangabe; Codes bleiben wie heute (2026-11-13)
  - Das Fehlerkonzept wird in der Architektur verankert, damit es ohne Erinnerung weiter befolgt wird (2026-11-13)
  - Fehlerkonzept: ein gemeinsames Enum als Schlüssel; der Erzeuger wählt den Schlüssel, Api hält genau eine Tabelle Schlüssel → Status, Code, Text; nur Api kennt Status und Code (2026-11-13)
  - Schlüssel fein je Ursache (2026-11-13)
  - Ort: alles in Domain an einem Ort; Aufteilen dort erlaubt, falls das Enum zu groß wird (2026-11-13)
  - Die 403-Korrektur wird nicht einzeln umgesetzt, sondern durch das Enum abgelöst (2026-11-13)
  - R-ERR-1 wird angepasst; Wortlaut zur Freigabe vorgelegt (2026-11-13)
  - Umfang: alle drei Stellen werden auf 403 umgestellt, gemeinsamer Code variant_filter_owner_mismatch (2026-11-13)
  - Eigener Task, weil der Befund in TASK-014 außerhalb dessen Auftrags lag (2026-11-13)
- References: TASK-014 (Notizen, Abschluss); R-ERR-2 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, filtered_cache_error); src/Application/cache.rs (SnvCacheAccessError); src/Application/filtered_cache.rs (FilteredCacheError); docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Verankerung in der Architektur, Gruppieren ähnlicher Fehler (e5352b2532ca)

## 2026-11-13 — Verankerung in der Architektur, Gruppieren ähnlicher Fehler

### Discussed

- Projektinhaber: Das Vorgehen muss in die Architektur, damit es später ohne Erinnerung befolgt wird. Befürchtung: Die Klausel „neuer Eintrag, wenn kein vorhandener passt“ erzeugt ähnliche Einträge nebeneinander (Beispiel: „Patient konnte nicht geladen werden“, „… nicht aus der DB geladen“, „… wegen falscher PIZ“).
- KI: Kriterium für einen eigenen Eintrag ist, ob der Aufrufer eine andere Antwort braucht (anderer Status oder andere Meldung bzw. andere Reaktion). Im Beispiel sind die ersten beiden derselbe Eintrag (Unterschied gehört ins Detail); „falsche PIZ“ ist ein eigener Eintrag, weil das ein Fehler des Clients ist (4xx) und kein interner (5xx). „Ähnlich“ lässt sich nicht maschinell prüfen; Absicherung: ein Ort, Kommentar je Eintrag, wann er gilt, und jeder neue Eintrag wird im Umsetzungsplan mit Begründung genannt.
- Verankerung: R-ERR-1 neu, neue Regel R-ERR-4 zum Gruppieren, Architekturtest, und „Required on use“ für PluginEndpointError, sodass der Hook vor neuem Fehlercode die Beschreibung des Fehlerkonzepts verlangt.
- „Tabelle in Api“ erklärt: der Nachschlageschritt Schlüssel → Status, Code, Text aus dem Modell des Projektinhabers, technisch eine einzige Funktion.

### Decided

- Variante A für Detailfehler. Konzept wird in der Architektur verankert.

### Open

- Freigaben: Zuschnitt (Story, Tasks), Wortlaut R-ERR-1 und R-ERR-4, Pflichtlektüre.
