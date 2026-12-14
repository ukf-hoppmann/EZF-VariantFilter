# NEW-table-row-design — Datendesign der Variantentabelle: eine Zeile je Variante, gemeinsame und patientenindividuelle Annotationen

## State

- Goal/Status: Angelegt; Anforderungen des Projektinhabers stehen, die Zeilenform ist als Entwurf in der Spec. (2026-12-14)
- Next step: Offene Punkte zur Zeilenform mit dem Projektinhaber klären, dann Spec festschreiben; Endpunkte danach als Tasks. (2026-12-14)
- Open:
  - Zeile verschachtelt (`general`/`specific`) oder flach mit den Spaltenschlüsseln als Feldnamen (2026-12-14)
  - Wie die UI die Spalten erfährt (Spaltenkatalog mit Gruppe, Patient, Datentyp) und woher (2026-12-14)
  - Werte typisiert ausliefern (Zahl, Text, Wahrheitswert) statt alles als Text (2026-12-14)
  - Abgeleitete Werte je Patient oder Zeile (MOI-Ergebnis, Lesetiefe) in der Zeile; Bezug zu `TASK-033` (2026-12-14)
  - Patientenrolle (Index, Vater, Mutter) in der Antwort oder aus der UI (2026-12-14)
- Decided:
  - Eine Zeile je Variante (2026-12-14)
  - Annotationen getrennt in gemeinsam (für alle gültig) und patientenindividuell (nur für den Patienten gültig) (2026-12-14)
  - Die Form muss AG Grid (Infinite Row Model) Filtern, Sortieren und Spaltenbildung direkt erlauben (2026-12-14)
  - Story unter `EPIC-001`; der Umbau der Endpunkte folgt als Tasks darunter (2026-12-14)
- References: Spec NEW-table-row-design_spec.md; STORY-011, STORY-009, TASK-033, TASK-041, TASK-045; docs/development/interfaces/table-view.md

State confirmed after entry 2026-12-14 — Anlass und Anforderungen

State confirmed after entry 2026-12-14 — Anlass und Anforderungen (5b7f555385b0)

## 2026-12-14 — Anlass und Anforderungen

### Discussed

- Anlass: Eine Beispielantwort von `GET /getSnvTable` zeigt, dass `raw_data` die Annotationen je Vorkommen verknüpft (`annotation_maps`). Gemeinsame Annotationen (hugo_symbol, transcript, CChange, AAChange) stehen bei einem Trio also je Patient einmal als Verweis da; der Text steht nur einmal, weil die DB je (Name, Wert) einen Datensatz hält. Welche Annotation gemeinsam oder individuell ist, steht nicht in der Antwort.
- Die Trennung gibt es nur intern (`SnvLookups::general_of` / `specific_of`, `TASK-045`) und in der Tabellenabfrage (Spaltenschlüssel `general:<name>`, `specific:<patient>:<name>`), nicht in der ausgelieferten Form. Das war in `STORY-011` am 2026-11-25 als Wunsch des Projektinhabers genannt (Map je Variante, gemeinsam einmal, individuell je Patient); entschieden wurde damals nur die interne Sicht.
- Abweichende gemeinsame Werte: Das Backend filtert und sortiert über die Vereinigung der Werte und meldet `GENERAL_ANNOTATION_MISMATCH`; eine Regel „erstes Vorkommen gewinnt“ gibt es nicht. Die Zeilenform muss dazu passen (gemeinsamer Wert als Liste).
- Die UI wird erst gebaut; eine Änderung der Antwortform bricht nichts.
- Rolle der Endpunkte: `POST /filterSnvData` wendet den fachlichen Filter (`FilterSettings`, MOI, Stringent) an und legt das Ergebnis in der Sitzung ab; das ändert die Quelle der Tabelle (`loaded` → `filtered`, `null` setzt zurück). `GET /getSnvTable` liest Seiten der aktuellen Quelle mit dem Filter und der Sortierung von AG Grid. Beide liefern Zeilen derselben Tabelle; `raw_data` in der Filterantwort stammt aus der Zeit vor dem Tabellen-Endpunkt (`TASK-010`). Die Endpunkte werden später besprochen.

### Decided

- Anforderungen des Projektinhabers: eine Zeile je Variante; gemeinsame und individuelle Annotationen getrennt; AG-Grid-tauglich (filterbar, sortierbar); Grundlage der Darstellung.
- Eigene Story unter `EPIC-001`; Endpunkte als Tasks darunter.

### Open

- Siehe Kopf.
