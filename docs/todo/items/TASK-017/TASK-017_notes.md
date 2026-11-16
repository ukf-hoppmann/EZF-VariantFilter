# TASK-017 — Gemeinsames Fehler-Enum einführen und Cache-/Owner-Fehler umstellen

## State

- Goal/Status: Abgeschlossen; vom Projektinhaber am 2026-11-16 bestätigt und in main gemergt.
- Next step: TASK-018 (Ladefehler auf das gemeinsame Enum).
- Open:
  - Ob der Ladeendpunkt bei Cache-Ausfall auf variant_filter_cache_failed wechselt, klärt TASK-018 (2026-11-16)
  - plugin_cancelled und not_supported als Einträge: klärt TASK-019 (2026-11-16)
- Decided:
  - Plan §1–§7 freigegeben; alle Empfehlungen übernommen: D1 Domain/Error.rs mit VariantFilterError; D2 Race-Fall im publish = OwnerMismatch (403); D2b begin_load prüft den Besitzer (§5 inklusive); D3 ein Eintrag CacheCapacity, zwei Fehlereinträge SnvCacheFailed und FilteredCacheFailed; D4 jetzt nur SnvCacheNotFound; D5 docs/development/interfaces/error-handling.md mit Index und Required on use für PluginEndpointError und VariantFilterError; D8 Textänderungen der zusammengeführten Einträge (2026-11-16)
  - D7: Fremder Eintrag in Endpunkt-Tests über eine Fake-Host-Datenbank in tests/helpers/ (Ersatz nur für die Datenbankfunktion des Hosts, keine Produktionsänderung); Stopp und Rückfrage, falls der Aufwand unerwartet groß wird (2026-11-16)
  - D6: Die Übersetzungsfunktion wird für Tests sichtbar gemacht (Api und nur error_response auf pub); der Tabellentest liegt in tests/, kein Inline-Test (2026-11-16)
  - Konzept, Ort, Feinheit, Gruppieren, Variante A: siehe Spec der Story (2026-11-13)
  - Umfang dieses Tasks: Enum, Übersetzung, Fehler beider Caches, Owner-Vergleich in filter_snv_data, SnvLoadError::OwnerMismatch; Beschreibung des Fehlerkonzepts und Eintrag Required on use (2026-11-13)
  - Fremder Cache-Eintrag liefert an allen Endpunkten 403 variant_filter_owner_mismatch; alle übrigen Status und Codes bleiben (2026-11-13)
  - Tests zuerst, je Endpunkt ein Test für den 403-Fall (2026-11-13)
  - R-ERR-1 neu und R-ERR-4 sind freigegeben und in architecture.md eingetragen (2026-11-13)
- References: Spec der Story STORY-006_spec.md; Notizen der Story; TASK-014; TASK-012; TASK-018, TASK-019; R-ERR-1, R-ERR-2, R-ERR-4, R-LAYER-3, R-SEC-2, R-SEC-3 in docs/development/architecture.md; src/Api/mod.rs; src/Application/cache.rs; src/Application/filtered_cache.rs; src/Application/load.rs; docs/techdocs/interfaces.md

State confirmed after entry 2026-11-16 — Bestätigung und Merge (be6f9e81644d)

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
- Story STORY-006 unter EPIC-001 und die Tasks TASK-018 und TASK-019 angelegt. Das aktuelle Konzept steht in der Spec der Story; dieser Verlauf bleibt als Herleitung hier.
- docs/development/architecture.md geändert: R-ERR-1 neu gefasst mit Übergangsklausel, R-ERR-4 neu.

### Open

- Siehe Kopf; alles im Umsetzungsplan zu klären.

## 2026-11-16 — Umsetzungsplan: Klärung der offenen Punkte aus dem Code

### Discussed

- Befund A (Frage 2): SnvCacheError::OwnerMismatch in publish (cache.rs:286) ist nur durch einen Wettlauf erreichbar: zwei Benutzer laden mit derselben session_id gleichzeitig, der zweite begin_load ersetzt das aktive Ticket, das Publizieren des ersten sieht ein fremdes aktives Ticket. Die Prüfung auf session_key kann nie anschlagen. Damit ein weiterer, seltener 403-Fall; heute 500 variant_filter_load_failed.
- Befund B: SnvLoadError::OwnerMismatch (validate_request) ist über /loadSnvData nicht erreichbar, weil Api user_id der Anfrage und authenticated_user beide aus demselben principal.user_id setzt. begin_load prüft den Besitzer einer bestehenden Session nicht: lädt Benutzer B unter der session_id von A, gelingt das (200) und ersetzt den Eintrag von A. Die Spec behauptet, /loadSnvData melde einen fremden Eintrag mit 403; das stimmt nur für diesen toten Pfad. Abschlusskriterium 4 ist für /loadSnvData nur mit einer Prüfung in begin_load erfüllbar (D2b).
- Befund C: FilteredCacheError::OwnerMismatch ist über die Endpunkte nicht erreichbar: Api ruft FilteredResultCacheStore::current nie auf, publish überschreibt jeden Eintrag der session_id. Der Fall wird nur über die Übersetzung und Store-Tests abgesichert.
- Befund D: Die Codes sind heute je Kontext verschieden für dieselbe Ursache (Poisoned: variant_filter_cache_failed bei get/filter, variant_filter_load_failed beim Laden, variant_filter_result_cache_failed beim Filterergebnis-Cache). Ein Schlüssel kann nur eine Antwort haben. Damit alle Codes bleiben, bekommt jeder Cache seinen Fehlerschlüssel, und der Pauschalzweig Cache(_) in load_error bleibt übergangsweise bis TASK-018. TASK-018 muss klären, ob der Ladeendpunkt bei Cache-Ausfall auf variant_filter_cache_failed wechselt (Codeänderung) oder ein eigener Schlüssel bleibt.
- Befund E: R-LAYER-3 prüft in Domain-Modell- und Regeldateien, ob Codezeilen SnvFilter oder SnvLoad enthalten; Einträge des neuen Enums dürfen diese Zeichenfolgen nicht im Namen tragen (sonst Datei in CONTRACT_FILES aufnehmen, Regeländerung).
- Befund F: lib.rs nutzt nur to_string() der Cache-Fehler (on_session_closed, on_unload) und importiert Domain nicht; das neue Enum braucht Display und std::error::Error.
- Befund G: Das Testen eines fremden Eintrags über die Endpunkte braucht einen Eintrag von Benutzer A im privaten Cache der Plugin-Instanz. Ohne Produktionsänderung möglich über eine Fake-Host-Datenbank (PluginHostServicesV2, AbiBuffer::from_vec sind im SDK vorhanden und über PluginContracts erreichbar).
- Befund H: Die Übersetzungsfunktion liegt in dem privaten Modul Api; ein Test ihrer Werte aus tests/ ist ohne Sichtbarkeitsänderung nicht möglich. Inline-Tests sind laut Skill testing nur mit Entscheidung des Projektinhabers erlaubt; TASK-012 verschiebt die vorhandenen.
- Befund I: Ort der Beschreibung: docs/techdocs/interfaces.md ist für Menschen, wächst und wäre als Pflichtlektüre zu lang; docs/development/interfaces* existiert nicht.

### Decided

- Nichts entschieden; alle Punkte stehen mit Empfehlung im Plan zur Entscheidung (D1–D8).

### Open

- D1–D8 siehe Kopf.

## 2026-11-16 — D6 entschieden, D7 erläutert

### Discussed

- D6: Die Funktion liegt im privaten Modul Api und ist aus tests/ (eigene externe Crate) nicht erreichbar. Optionen: (A) Inline-Test in src/Api/mod.rs: weicht von der Testing-Regel ab und vergrößert TASK-012; (B) Api und nur error_response auf pub, Tabellentest in tests/: vergrößert die Oberfläche um eine Funktion, manifest und handle bleiben pub(crate); (C) nur Endpunkte, CacheCapacity über Umgebungsvariable: Fehlereinträge und Filter-OwnerMismatch blieben ohne Wertprüfung. Empfehlung der KI nach erneuter Prüfung: B.
- D7: Rückfrage des Projektinhabers, ob dahinter ein Mock für den Datenbankaufruf stehe. Antwort der KI: ja, im Kern ein Ersatz für die Schnittstelle des Hosts; der gesamte Plugin-Code läuft echt, nur die vom Host gelieferte Datenbankfunktion liefert eine feste Antwort.

### Decided

- D6: Variante B.

### Open

- D7 (Entscheidung steht aus), D1–D5, D8 und D2b unverändert.

## 2026-11-16 — D7 entschieden

### Discussed

- Projektinhaber bestätigt nach der Erläuterung (Ersatz nur für die Datenbankfunktion des Hosts) die Fake-Host-Datenbank.

### Decided

- D7: Fake-Host-Datenbank als Testhilfe, keine Änderung an src/.

### Open

- Open from 2026-11-16 (D7) resolved: siehe oben. Offen bleiben D1–D5, D8, D2b und die Freigabe der Schritte §1–§7.

## 2026-11-16 — Freigabe des Plans

### Discussed

- Projektinhaber übernimmt alle Empfehlungen (D1–D5, D8, D2b) und gibt den Plan §1–§7 frei. D6 (Variante B) und D7 (Fake-Host-Datenbank) waren bereits entschieden.

### Decided

- Siehe Kopf. Zuschnitt der Einträge: OwnerMismatch, CacheCapacity, SnvCacheFailed, FilteredCacheFailed, LoadFailed, SnvCacheNotFound.

### Open

- Open from 2026-11-16 (D1–D5, D8, D2b) resolved. Offen: TASK-018 (Code bei Cache-Ausfall im Ladeendpunkt), TASK-019 (plugin_cancelled, not_supported).

## 2026-11-16 — Umsetzung abgeschlossen

### Discussed

- §1 Fake-Host-Datenbank lief ohne Produktionsänderung; die Fixture brauchte ein vollständiges Patienten- und Analyse-Objekt (synthetische Testdaten), sonst scheitert das Laden an fehlenden Feldern.
- §1–§4: Die Endpunkt-Tests für fremde Benutzer waren rot (500 statt 403) und wurden mit §3 grün. Der Filterergebnis-Cache wurde zusammen mit §3 umgestellt, weil Api ihn sonst nicht über die Übersetzung nutzen konnte.
- §5: begin_load lehnt eine fremde Session ab (aktives Ticket oder Eintrag eines anderen Benutzers); /loadSnvData liefert dann 403 und der Eintrag von A bleibt lesbar. Die Prüfung in publish bleibt als Absicherung.
- Der 403 für den Filterergebnis-Cache ist über keinen Endpunkt auslösbar (current wird von Api nicht aufgerufen); abgesichert durch Store-Test und Übersetzungstest.
- §6: Beschreibung unter docs/development/interfaces/error-handling.md mit Index, Required on use in architecture.md, techdocs/interfaces.md und techdocs/architecture.md, Kopfkommentar von Api, tests/README.md.

### Decided

- Abschlusskriterien 1–9 erfüllt; Status Awaiting confirmation.

### Open

- Daily-Bericht und Versionserhöhung erst nach dem Merge.

## 2026-11-16 — Bestätigung und Merge

### Discussed

- Projektinhaber bestätigt TASK-017 und beauftragt den Merge nach main.

### Decided

- TASK-017 ist Completed und archiviert.

### Open

- Offen bleiben die Punkte für TASK-018 und TASK-019 (siehe Kopf).

