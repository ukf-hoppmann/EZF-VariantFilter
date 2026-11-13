# TASK-017 — Gemeinsames Fehler-Enum einführen und Cache-/Owner-Fehler umstellen

## State

- Goal/Status: Offen; am 2026-11-13 neu gefasst: erster Task der Story „Fehler einheitlich melden“ (Enum in Domain, eine Übersetzung in Api, Cache- und Owner-Fehler, dadurch 403). Noch kein Code.
- Next step: Umsetzungsplan mit Tests zuerst erstellen und dem Projektinhaber vorlegen.
- Open:
  - Datei- und Typname des gemeinsamen Enums in Domain (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar und damit ein weiterer 403-Fall (2026-11-13)
  - Ein oder zwei Einträge für „Cache voll“ (SNV-Cache und Filterergebnis-Cache haben heute verschiedene Texte bei 503) (2026-11-13)
  - Bekommen Fehler, die nur Api feststellt, ebenfalls Schlüssel (2026-11-13)
  - Ort der Beschreibung des Fehlerkonzepts für die Pflichtlektüre (2026-11-13)
- Decided:
  - Konzept, Ort, Feinheit, Gruppieren, Variante A: siehe Spec der Story (2026-11-13)
  - Umfang dieses Tasks: Enum, Übersetzung, Fehler beider Caches, Owner-Vergleich in filter_snv_data, SnvLoadError::OwnerMismatch; Beschreibung des Fehlerkonzepts und Eintrag „Required on use“ (2026-11-13)
  - Fremder Cache-Eintrag liefert an allen Endpunkten 403 variant_filter_owner_mismatch; alle übrigen Status und Codes bleiben (2026-11-13)
  - Tests zuerst, je Endpunkt ein Test für den 403-Fall (2026-11-13)
  - R-ERR-1 neu und R-ERR-4 sind freigegeben und in architecture.md eingetragen (2026-11-13)
- References: Spec der Story NEW-fehler-einheitlich-melden_spec.md (Konzept, Ist-Zustand, API-Vertrag); Notizen der Story; TASK-014 (Herkunft des Befunds); R-ERR-1, R-ERR-2, R-ERR-4, R-SEC-2, R-SEC-3 in docs/development/architecture.md; src/Api/mod.rs (filter_snv_data, get_snv_cache, cache_error, filtered_cache_error, load_error); src/Application/cache.rs; src/Application/filtered_cache.rs; docs/techdocs/interfaces.md

State confirmed after entry 2026-11-13 — Freigabe, Neufassung des Tasks, Story angelegt (1af86c8735c9)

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

## 2026-11-13 — Freigabe, Neufassung des Tasks, Story angelegt

### Discussed

- Projektinhaber hat den Wortlaut von R-ERR-1 und R-ERR-4, die Pflichtlektüre und den Zuschnitt freigegeben und um Übertragung des Besprochenen in die Items gebeten.

### Decided

- Open aus den vorigen Einträgen erledigt: Zuschnitt (Story mit drei Tasks), Wortlaut der Regeln, Detailfehler (Variante A), Gruppieren.
- TASK-017 neu gefasst (Titel, Ziel, Abschlusskriterien, Parent). Bisheriger Titel: „Owner-Mismatch der Caches mit Status 403 melden“; die 403-Korrektur bleibt als Abschlusskriterium enthalten.
- Story NEW-fehler-einheitlich-melden unter EPIC-001 und die Tasks NEW-ladefehler-umstellen und NEW-filterfehler-umstellen angelegt. Das aktuelle Konzept steht in der Spec der Story; dieser Verlauf bleibt als Herleitung hier.
- docs/development/architecture.md geändert: R-ERR-1 neu gefasst mit Übergangsklausel, R-ERR-4 neu.

### Open

- Siehe Kopf; alles im Umsetzungsplan zu klären.
