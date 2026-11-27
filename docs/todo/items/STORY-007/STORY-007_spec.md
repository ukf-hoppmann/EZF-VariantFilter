# STORY-007 — Spec

Aktueller Stand der Anforderung. Offene Punkte stehen in den Notizen; sie sind hier nicht entschieden.

## Entschieden (2026-11-25, aus `STORY-009`)

- Die Filtersettings der Sitzung werden Teil des Caches (`TASK-038`). Ohne Filtersettings ist die Quelle der Tabelle `loaded`, mit Settings `filtered`; der Stand der Sitzung sollte das widerspiegeln. Filtersettings = none/null ist der Reset auf `loaded`; ein `FilterSettings` ohne wirksame Einträge ist normales `filtered`.

## Entschieden (2026-11-27)

- Die Sitzung hält einen Sitzungs-Cache (`TASK-048`) mit den Teilcaches `raw`, `filtered`, `table_view` und `state`. Die angewendeten Filtereinstellungen, `kept_variant_count`, `applied_at` sowie Patienten, Analyse-IDs und Warnungen des Ladens liegen im Teilcache `state` (`TASK-038`). Er lebt mit der Sitzung (Standard 30 Minuten), nicht mit dem Filterergebnis; ist `raw` weg, gilt der Stand als „nichts geladen“.
- Jeder Teilcache hat einen eigenen Timer (Minuten oder `"session"`); Lesen erneuert Teilcache- und Sitzungs-Timer, auch das Lesen des Stands. Die Oberfläche fragt nur ab, solange der Datentab aktiv ist.
- Ein Filterlauf baut zuerst die Antwort und veröffentlicht Filterergebnis und Stand erst am Ende; ein fehlgeschlagener Lauf ändert den Stand nicht.
- `loading` wird mit dem Endpunkt gebaut (`TASK-039`); ein laufendes Ticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer als tot.

## Was und warum

Die Oberfläche hält keinen fachlichen Zustand. Nach dem Neuladen und jedes Mal, wenn ein Tab wieder in den Vordergrund kommt, fragt sie das Backend nach dem Stand der Sitzung und zeigt genau das an. Alle Tabs einer Sitzung zeigen denselben Stand. Die Filtermaske füllt sich aus den zuletzt angewendeten Filtereinstellungen, damit Filter und gefilterte Daten nie auseinanderlaufen.

## Vertrag, den die Oberfläche wünscht

`GET /getSnvState` (Name offen), ohne Parameter, Sitzung und Nutzer wie bei den anderen Endpunkten. Antwort `200` in jedem Fall:

```json
{
  "status": "loaded",
  "loading": false,
  "load_id": "…",
  "generation": 3,
  "patients": [{ "patient_id": "…", "analysis_id": "…" }],
  "variant_count": 12345,
  "annotation_names": ["hugo_symbol", "…"],
  "loaded_at": "2026-11-25T10:15:00Z",
  "warnings": [{ "code": "TEMPORARY_ANALYSIS_AUTO_SELECTION", "patient_id": "…", "analysis_id": "…", "message": "…" }],
  "filter": {
    "settings": { "…": "FilterSettings wie bei /filterSnvData" },
    "kept_variant_count": 321,
    "applied_at": "2026-11-25T10:20:00Z"
  }
}
```

Regeln:

- Nichts geladen: `{ "status": "none" }`; die übrigen Felder fehlen oder sind `null`.
- `filter` ist `null`, bis seit dem letzten Laden ein Filter erfolgreich lief. Ein neues Laden setzt es auf `null` (die alten Einstellungen können Patienten nennen, die nicht mehr geladen sind). Ein fehlgeschlagener Filterlauf ändert es nicht.
- `warnings` wie beim Laden, damit die Warnung zur vorläufigen Analyseauswahl auch nach dem Neuladen gezeigt werden kann.
- Ein abgelaufener Cache (TTL) gilt als „nichts geladen“.
- Fehler: `403 variant_filter_owner_mismatch`, wenn die Sitzung Daten eines anderen Nutzers hält; interne Fehler wie bei den anderen Endpunkten.
- Läuft gerade ein Ladevorgang: zusätzlich `"loading": true`, wenn das ohne großen Aufwand geht. Offen ist, ob sonst `"loading": false` gesendet wird.

## Heutiger Code (Fakten)

- `Application/cache.rs`: `SnvCacheEntry { session_key, user_id, load_id, generation, patient_ids, dataset, lookups, created_at }`; `SessionState.active_ticket` existiert, ist aber von außen nicht lesbar; `current()` räumt abgelaufene Sitzungen auf.
- `Application/load.rs::publish_loaded` baut die Antwort beim Laden (Patienten, Warnungen, Annotationsnamen) und speichert weder Patienten noch Warnungen.
- `Application/filtered_cache.rs`: `FilteredResultEntry` hält den Fingerprint, nicht die Einstellungen; die Lebensdauer beträgt 10 Minuten, beim SNV-Cache 30 Minuten. `current_for_generation` liefert bei anderer Generation `None`.
- `Api/mod.rs::owned_snv_entry` macht aus einem fehlenden Eintrag `SnvCacheNotFound`; der Zustandsendpunkt braucht eine Variante, die „nichts geladen“ akzeptiert.

## Randbedingungen

R-SEC-3 (Sitzung und Nutzer müssen bei beiden Caches passen), R-SEC-2 (keine Patientendaten in Diagnosen), R-CONC-1 (kein Lock über Arbeit hinweg), R-CACHE-1 und R-CACHE-4 (was die Caches halten dürfen; Einträge sind unveränderlich), R-ERR-1 und R-ERR-4 (kein neuer Fehlereintrag nötig), R-API-1 (nur im Manifest deklarieren), R-LAYER-3 (Antworttypen liegen in `Domain/SnvLoad.rs` oder `SnvFilter.rs`).

## Betroffene Dateien (erwartet)

`Api/mod.rs`, `Application/cache.rs`, `Application/load.rs`, `Application/filtered_cache.rs`, `Domain/SnvLoad.rs`, `docs/development/interfaces/snv-load.md`, `docs/techdocs/interfaces.md`, Tests unter `tests/implementation/`.

## Abnahme

Die Abschlusskriterien von `STORY-007` und ihrer Tasks.
