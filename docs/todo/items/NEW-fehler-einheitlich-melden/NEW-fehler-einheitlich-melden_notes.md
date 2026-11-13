# Fehler einheitlich melden: ein Schlüssel-Enum, eine Übersetzung

## State

- Goal/Status: Offen; Konzept mit dem Projektinhaber entschieden, Spec aktuell, Architekturregeln R-ERR-1 und R-ERR-4 eingetragen, noch kein Code.
- Next step: Umsetzungsplan für TASK-017 (Tests zuerst) erstellen und zur Freigabe vorlegen.
- Open:
  - Datei- und Typname des gemeinsamen Enums in Domain (2026-11-13)
  - Ist SnvCacheError::OwnerMismatch (cache.rs:287) im Ladeablauf erreichbar (2026-11-13)
  - Bedeuten die doppelt definierten Varianten in beiden Caches dasselbe; ein oder zwei Einträge bei 503 (2026-11-13)
  - Bekommen Fehler, die nur Api feststellt, ebenfalls Schlüssel (2026-11-13)
  - „Required for parent: Yes“ gegenüber EPIC-001 von der KI gesetzt; Projektinhaber kann es auf No ändern (2026-11-13)
- Decided:
  - Ein gemeinsames Fehler-Enum als Schlüssel; der Erzeuger wählt den Schlüssel, Api hält genau eine Übersetzung Schlüssel → Status, Code, Text; nur Api kennt Status und Code (2026-11-13)
  - Schlüssel fein je Ursache (2026-11-13)
  - Ort: alles in Domain an einem Ort; Aufteilen dort erlaubt (2026-11-13)
  - Gruppieren: eigener Eintrag nur bei anderer Antwort für den Aufrufer; neuer Eintrag wird im Umsetzungsplan begründet (R-ERR-4) (2026-11-13)
  - Detailfehler Variante A: je ein Schlüssel mit Detailangabe; Codes bleiben (2026-11-13)
  - Bestehende Codes bleiben; einzige Änderung für Clients ist 403 statt 500 bei fremdem Cache-Eintrag (2026-11-13)
  - Die 403-Korrektur wird nicht einzeln umgesetzt, sondern durch das Enum abgelöst (2026-11-13)
  - Verankerung in der Architektur: R-ERR-1 neu, R-ERR-4 neu, Architekturtest, Pflichtlektüre für PluginEndpointError (2026-11-13)
  - Zuschnitt: Story unter EPIC-001 mit drei Tasks; TASK-017 ist der erste (2026-11-13)
- References: Spec NEW-fehler-einheitlich-melden_spec.md; TASK-017 (Notizen mit dem vollständigen Diskussionsverlauf), NEW-ladefehler-umstellen, NEW-filterfehler-umstellen; R-ERR-1, R-ERR-2, R-ERR-4, R-LAYER-1, R-SEC-2 in docs/development/architecture.md; docs/techdocs/interfaces.md; src/Api/mod.rs

State confirmed after entry 2026-11-13 — Entstehung und Entscheidungen (ea3f5ef26dcf)

## 2026-11-13 — Entstehung und Entscheidungen

### Discussed

- Themenplan: (1) Soll es ein gemeinsames Fehler-Enum geben, (2) wo liegt es, (3) wer legt Status und Code fest, (4) wie werden ähnliche Fehler zusammengehalten, (5) Detailfehler, (6) Verankerung, (7) Zuschnitt.
- (1) Gemeinsames Enum. Ausgangspunkt war TASK-017 (fremder Cache-Eintrag wird je Endpunkt als 403 oder 500 gemeldet). Optionen: (a) kleiner Helper in Api nur für die 403-Antwort — erste Empfehlung der KI, zurückgezogen, weil die Duplikate (OwnerMismatch in vier Enums, Poisoned und CapacityExceeded doppelt) bleiben; (b) nur die geteilte Ursache als ein CacheError für beide Stores, Use-Case-Enums betten ihn ein — Vorschlag der KI, vom Projektinhaber nicht übernommen; (c) ein gemeinsames Enum mit allen Fehlern des Moduls — Wunsch des Projektinhabers. Einwände der KI gegen (c): Funktionen können formal Fehler liefern, die bei ihnen nie vorkommen; das Enum kann zur Sammelstelle werden. Bewertung: beherrschbar. Der alte R-ERR-1 („je Use Case ein eigenes Enum“) war strenger als nötig; wichtig ist nur, dass Application kein HTTP kennt.
- (2) Ort. KI empfahl, technische Ursachen getrennt in Application zu halten; Projektinhaber entschied: alles in Domain, ein Ort, dort darf geteilt werden.
- (3) Status und Code. KI schlug eine Zwischenstufe „Fehlerart“ am Eintrag vor; Projektinhaber: Der Erzeuger kennt nur den Schlüssel, Api schlägt den festen Wert nach. Das ist die bisherige Übersetzung, aber einmal statt viermal. Der Host (Core) liegt außerhalb des Scopes; sein Antworttyp wird nur in Api verwendet.
- (4) Gruppieren. Befürchtung des Projektinhabers: Die Erlaubnis, neue Einträge anzulegen, erzeugt ähnliche Einträge nebeneinander. Kriterium der KI: eigener Eintrag nur, wenn der Aufrufer eine andere Antwort braucht. „Ähnlich“ ist nicht maschinell prüfbar; Absicherung über einen Ort, Kommentar je Eintrag und Begründung im Umsetzungsplan.
- (5) Detailfehler. Variante A (ein Schlüssel mit Detail) gegen Variante B (jedes Detail ein eigener Schlüssel mit eigenem Code; genauer, ändert aber den API-Vertrag, 16 weitere Zeilen).
- (6) Verankerung. Projektinhaber will nicht erinnern müssen: Regeln in architecture.md, Architekturtest, Pflichtlektüre über „Required on use“.
- (7) Zuschnitt. Umfang (9 Enums, rund 45 Varianten, rund 145 Verwendungen) ist für einen Task zu breit.

### Decided

- Alle Punkte wie im Kopf unter „Decided“. Projektinhaber hat am 2026-11-13 den Wortlaut von R-ERR-1 und R-ERR-4, die Pflichtlektüre und das Anlegen von Story und Tasks freigegeben.

### Open

- Siehe Kopf.
