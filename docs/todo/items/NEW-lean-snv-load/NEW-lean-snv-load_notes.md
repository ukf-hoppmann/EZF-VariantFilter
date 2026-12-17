# NEW-lean-snv-load — SNV-Laden verschlanken: nur benötigte Daten, Annotationen als Werte

## State

- Goal/Status: Ursache eingegrenzt (Antwort der Ladeabfrage zu groß); Richtung „nur Benötigtes, Annotationen als Werte“ besprochen, noch nicht umgesetzt. (2026-12-17)
- Next step: Annotationszahl je Variante der Testdaten klären, offene Punkte entscheiden, dann Spec fertigstellen und umsetzen. (2026-12-17)
- Open:
  - Seitenweises Laden zusätzlich, damit auch 100k Varianten je Patient gehen (2026-12-17)
  - Ob die Anzeige von Pipeline, Referenzgenom und Probe mit dem Laden kommt oder aus `GET /getPatientAnalyses` (2026-12-17)
  - Wie allgemeine und patientenspezifische Annotationen in der Abfrage getrennt werden (2026-12-17)
  - Ob das interne Rohmodell (`SnvRawData`) mit verschlankt wird (2026-12-17)
  - Rückmeldung an das SDK-Team: Größenlimit dokumentieren, Fehlermeldung verbessern (2026-12-17)
- Decided:
  - Nur laden, was für Zuordnung, Filter und Anzeige gebraucht wird; jedes Feld kritisch prüfen (2026-12-17)
  - Patientendaten nicht optimieren, sie fallen kaum ins Gewicht (2026-12-17)
  - Annotationen nur als Name und Wert übernehmen; allgemeine einmal je Variante (2026-12-17)
  - Kein Laden pro Patient als Notlösung (2026-12-17)
- References: Spec NEW-lean-snv-load_spec.md; STORY-001, STORY-004, STORY-011, TASK-029, TASK-045; sql/snv_loaded.sql

State confirmed after entry 2026-12-17 — Ladefehler bei drei Patienten und Richtung der Korrektur (fd6a8eec5b0a)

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
