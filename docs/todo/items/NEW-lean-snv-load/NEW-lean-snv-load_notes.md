# NEW-lean-snv-load — SNV-Laden verschlanken: nur benötigte Daten, Annotationen als Werte

## State

- Goal/Status: Schritt 1 umgesetzt (ungenutzte Spalten und Tabelle `variants` raus, Tests grün); reicht laut Messung allein nicht, Schritt 2 (Annotationen flach) nötig. (2026-12-17)
- Next step: Schritt 2 planen: allgemeine Annotationen einmal je Variante, patientenspezifische je Vorkommen, ohne `annotation_maps` in der Antwort. (2026-12-17)
- Open:
  - Wie eine abweichende allgemeine Annotation (`GENERAL_ANNOTATION_MISMATCH`) ohne Zuordnungszeilen erkannt wird (2026-12-17)
  - Seitenweises Laden zusätzlich, damit auch 100k Varianten je Patient gehen (2026-12-17)
  - Ob die Anzeige von Pipeline, Referenzgenom und Probe mit dem Laden kommt oder aus `GET /getPatientAnalyses` (2026-12-17)
  - Rückmeldung an das SDK-Team: Fehlermeldung bei Überschreiten von 64 MiB verbessern (2026-12-17)
- Decided:
  - Nur laden, was für Zuordnung, Filter und Anzeige gebraucht wird; ungenutzte Spalten raus, bei Bedarf zurückholen (2026-12-17)
  - Patientendaten nicht gezielt optimieren, sie fallen kaum ins Gewicht (2026-12-17)
  - `annotation_maps` bleibt nur als Join in der DB, wird nicht übertragen (2026-12-17)
  - Allgemeine Annotationen einmal je Variante für alle Patienten, keine doppelte Datenhaltung; patientenspezifische bleiben je Vorkommen (2026-12-17)
  - Kein Laden pro Patient als Notlösung (2026-12-17)
- References: Spec NEW-lean-snv-load_spec.md; STORY-001, STORY-004, STORY-011, TASK-029, TASK-045; sql/snv_loaded.sql

State confirmed after entry 2026-12-17 — Schritt 1 umgesetzt, Messung, Zuordnungstabelle (0e242f5b0ab5)

## 2026-12-17 — Ladefehler bei drei Patienten und Richtung der Korrektur

### Discussed

- Topic plan: (1) Ursache des Fehlers, (2) Lösungsrichtungen, (3) „aktiv“ im Schema, (4) welche Daten wirklich gebraucht werden, (5) geschätzte Ersparnis.
- (1) Ursache: `POST /loadSnvData` mit drei Testpatienten (Familie 2, je ca. 5.000 zufällige Varianten) endet mit HTTP 500. Laut Host-Log ist die Auswahlprüfung in 8 ms fertig, die Ladeabfrage braucht 23,9 s und liefert eine Zeile; etwa 2 s später meldet die Datenbank-Capability `plugin returned an invalid response buffer`. Versuche des Projektinhabers: jeder Patient allein und jedes Paar laden, alle drei nicht. Folgerung: Die Antwort der Ladeabfrage (ein einziger JSON-Text mit allen Tabellen) überschreitet ein Größenlimit oder eine Allokation beim Transport über die ABI. Das Limit selbst ist im SDK nicht einsehbar.
- (1) Die abgewählten Patienten werden nicht mitgeladen: Die Ladeabfrage liest nur die `selections` des Requests; „Fällt beim nächsten Laden weg“ betrifft den Cache.
- (2) Optionen:
  - A Pro Patient laden und zusammenführen: einfach, aber die Grenze hängt dann am größten Patienten; 100k Varianten eines Patienten scheitern weiterhin. Abgelehnt als Notlösung.
  - B Nur Benötigtes laden, Annotationen flach als Werte: verkleinert die Daten stark, auch die Laufzeit; skaliert aber weiter linear.
  - C Typisierte Zeilen statt eines JSON-Texts und seitenweises Laden (Keyset-Paging): jede Antwort bleibt begrenzt, unabhängig von der Datenmenge.
  - D Limit im Host erhöhen: verschiebt nur die Grenze, der Text liegt mehrfach im Speicher. Streaming im SDK wäre eine echte Infrastruktur-Lösung, betrifft aber alle Plugins.
  - Empfehlung der KI: B zuerst, C zusätzlich für große Datenmengen; D als Rückmeldung an das SDK-Team.
- (3) Laut ERD haben die genomischen Tabellen (patients bis annotation_maps) kein Feld `active`; es gibt es nur bei Formular- und Prozesstabellen. Was relevant ist, bestimmt allein die gewählte Analyse.
- (4) Im Code genutzt werden: Patient `id`, Vor- und Nachname, PIZ; die Kette samples → sequences → seq_ana_maps nur für die Zuordnung Analyse → Patient (`Domain/Dataset.rs`); Analyse `id`; Tabelle `variants` nur für die Anzahl; simple_variants Chromosom, Start, Ende, Ref, Alt, Typ, `variant_id`; Vorkommen `id`, `variant_id`, `analysis_id`; Annotationen Name und Wert. Ungenutzt sind alle `created_at`, `changed_at`, `created_by`, die Allel-Hashes, `tool_id`, `qc`, `sequence_metadata`, `file_id`, Geburtsdatum und Geschlecht. Datumsangaben braucht nur die Analyseauswahl (eigene Abfrage `patient_analyses.sql`).
- (4) Sichere Zuordnung: Das Paar Patient/Analyse kommt aus dem Request und wird von der Auswahlprüfung in der DB bestätigt. Die Ladeabfrage kann dieselbe Bedingung als Join erzwingen, ohne die Kette zu übertragen. Je Vorkommen reichen dann Vorkommens-Id, `variant_id` und Analyse; je Variante `variant_id` plus Position und Allele.
- (4) Annotationen heute: jeder Annotationsdatensatz mit `id`, `created_at`, `changed_at`, `created_by`; je Annotation und Vorkommen eine Zeile in `annotation_maps` mit zwei UUIDs. Gleiche Name/Wert-Paare sind in der DB schon ein gemeinsamer Datensatz.
- (5) Schätzung (Annahme: 50 Annotationen je Variante, die Hälfte der Werte eindeutig; nicht gemessen): heute ca. 13 KB je Vorkommen, davon ca. 12 KB Annotationen. Nur Metadaten entfernen spart ca. 28 %; Annotationen flach als Name/Wert spart insgesamt ca. 86 % (Faktor ca. 7). Etwa ein Viertel kommt von den Metadaten, über die Hälfte vom Wegfall der Ids und der Zuordnungstabelle. Für 15.000 Vorkommen: ca. 200 MB → ca. 27 MB JSON. 100k Varianten × 3 Patienten wären auch schlank noch ca. 540 MB.

### Decided

- Ein Task für die Korrektur unter `EPIC-001` (Wunsch des Projektinhabers).
- Patientendaten werden nicht optimiert; sie sind klein und helfen nicht weiter.
- Nur laden, was tatsächlich gebraucht wird; jedes Feld wird kritisch geprüft.
- Annotationen nur als Werte übernehmen, und zwar je Variante einmal insgesamt, nicht je Patient (für allgemeine Annotationen; patientenspezifische wie Zygosität bleiben je Vorkommen, siehe `STORY-011`).
- Laden pro Patient (Option A) wird nicht verfolgt.

### Open

- Siehe Kopf.

## 2026-12-17 — Schritt 1 umgesetzt, Messung, Zuordnungstabelle

### Discussed

- Ursache bestätigt: Das SDK lehnt jeden ABI-Buffer über 64 MiB ab (`MAX_ABI_BUFFER_BYTES` in `PluginAbi/src/lib.rs` der gepinnten SDK-Revision); die Antwort der Datenbank-Capability ist so ein Buffer.
- Auftrag des Projektinhabers: In der Abfrage alles entfernen, was gerade nicht gebraucht wird; bei Bedarf zurückholen.
- Umgesetzt (Schritt 1): Abfrage und `Domain/RawData.rs` ohne `created_at`, `changed_at`, `created_by`, Allel-Hashes, `tool_id`, `qc`, `sequence_metadata`, `file_id`, Proben- und Analysefelder, Geburtsdatum, Geschlecht; Tabelle `variants` entfällt (Variantenzahl = Zahl der `simple_variants`). `samples`, `sequences`, `seq_ana_maps` bleiben nur als Schlüssel, weil die Prüfung „eine Analyse gehört genau einem Patienten“ (`TASK-046`) sie nutzt. Demo-Daten, Fixtures, Tests und Doku angepasst; alle Tests grün.
- Messung mit dem Generator des Seed-Skripts (`tests/fixtures/molgen/seed_molgen.py`, Seed 1, 3 Patienten × 5.000 zufällige Varianten, 30 Annotationen je Vorkommen, davon 5 patientenspezifisch; Skript im Scratchpad der Sitzung):
  - vorher: 80,2 MiB übertragen, davon `annotation_maps` 55 MiB. Zwei Patienten liegen bei ca. 53 MiB, passt zur Beobachtung.
  - nach Schritt 1: 67,5 MiB (−16 %), weiterhin über 64 MiB. Schritt 1 behebt den Fehler allein nicht.
  - flach (allgemeine Annotationen einmal je Variante, patientenspezifische je Vorkommen, keine Zuordnungstabelle): 18,0 MiB (−78 %).
- Korrektur der früheren Schätzung: Nicht die Metadaten, sondern die Zuordnungszeilen (zwei UUIDs je Annotation und Vorkommen) machen den Großteil aus.
- Frage des Projektinhabers: Kann `annotation_maps` durch Joins wegfallen? Antwort: In der DB ist sie die einzige Verbindung zwischen Annotation und Vorkommen und bleibt im Join; übertragen werden muss sie nicht. Die Zuordnung ist eindeutig: allgemeine Annotationen hängen an der Variante, patientenspezifische am Vorkommen, und das Vorkommen über die Analyse am Patienten.
- Hochrechnung: 100k Varianten × 3 Patienten wären auch flach ca. 360 MiB; dafür bleibt seitenweises Laden nötig.
- Offener Punkt für Schritt 2: Das Plugin erkennt heute eine abweichende allgemeine Annotation, indem es die Wertemengen je Patient vergleicht (`Domain/Lookups.rs`). Aus einer Liste je Variante allein ist nicht zu unterscheiden, ob zwei Werte von zwei Patienten stammen oder bei allen Patienten beide vorkommen.

### Decided

- Ungenutzte Spalten sind entfernt; sie kommen zurück, wenn sie gebraucht werden.
- `annotation_maps` wird nicht mehr übertragen, nur noch im Join genutzt (Umsetzung in Schritt 2).
- Allgemeine Annotationen werden einmal je Variante für alle Patienten geladen; patientenspezifische bleiben je Vorkommen (Umsetzung in Schritt 2).

### Open

- Siehe Kopf.

