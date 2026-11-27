# TASK-038 — Spec

Aktueller Stand der Anforderung. Die Wege dorthin stehen in den Notizen; die Entscheidungen der Story stehen auch in `STORY-007`.

## Was und warum

Der Sitzungs-Cache (`TASK-048`) bekommt den Teilcache `state`. Er hält die kleinen Fakten über die Sitzung, die sich sonst nirgends rekonstruieren lassen. Der Endpunkt für den Sitzungsstand (`TASK-040`) liest sie, damit die Oberfläche nach einem Neuladen oder Tab-Wechsel denselben Stand zeigt; `STORY-009` braucht die Einstellungen, um die Tabellenquelle zu bestimmen (`loaded` oder `filtered`) und ein abgelaufenes Filterergebnis neu zu bauen.

## Inhalt von `state` (entschieden 2026-11-27)

| Feld | Woher |
|---|---|
| `load_id`, `generation`, `loaded_at` | aus dem Eintrag in `raw`, nichts Neues gespeichert |
| `variant_count`, `annotation_names` | aus dem Datensatz abgeleitet |
| `patients` (je `patient_id`, `analysis_id`), `warnings` | in `state` gespeichert, als ein typisierter Block mit denselben Typen wie die Ladeantwort (`Domain/SnvLoad.rs`) |
| `filter` (`settings`, `kept_variant_count`, `applied_at`) | in `state` gespeichert; `none` bis zum ersten erfolgreichen Filterlauf seit dem Laden |

Die Antwort beim Laden wird aus denselben Daten gebaut, die `state` speichert.

## Verhalten

- **Laden:** `state` wird im selben Schritt wie `raw` veröffentlicht, damit kein Leser „geladen, aber keine Patienten“ sieht. Dafür nimmt `SnvCacheStore::publish` den Block der Lade-Fakten mit. Ein neues Laden ersetzt `state`; der angewendete Filter ist danach `none`.
- **Filterlauf:** Zuerst wird die Antwort gebaut, erst danach werden Filterergebnis und angewendeter Filter gemeinsam (unter einer Sperre) veröffentlicht. Ein fehlgeschlagener Lauf ändert weder das Filterergebnis noch den Stand. Der gemeinsame Aufruf ist eine Methode am Zugang `filtered`.
- **Reset:** Der Cache bietet eine Funktion, die den angewendeten Filter auf `none` setzt (Quelle danach `loaded`). Der Endpunkt dafür gehört zu `STORY-009`.
- **Lebensdauer:** eigener Timer `state.ttl_minutes` (Minuten oder `session`, Standard `session`); `state` wird mit `raw` gelöscht und ist nur für dessen Generation gültig (R-CACHE-3). Lesen erneuert Teilcache- und Sitzungs-Timer. Der Eigentümer wird wie bei allen Teilcaches im Kern geprüft (R-SEC-3).
- **Grenzen:** `state` hält nur Zahlen, IDs, Namen, Zeitstempel, Warnungen und Einstellungen, keine Datensätze (R-CACHE-1).

## Wortlaut für die Architekturdatei (vom Projektinhaber freigegeben am 2026-11-27)

Ergänzung von R-CACHE-6 (mit dem Konfigurationsschlüssel `state.ttl_minutes`, Standard `session`; geschrieben wird sie mit der Umsetzung): „The sub-cache `state` holds small facts about the session: the patients of the load with their analysis ids, the warnings of the load, and the applied filter (its settings, the count of kept variants, and the time it was applied). It holds no data records. It is written together with `raw` when a load is published and together with `filtered` when a filter run is published, and it is cleared with `raw`.“

## Betroffene Dateien (erwartet)

`Application/session_cache/` (neuer Zugang `state`, Änderungen an `mod.rs`, `raw.rs`, `filtered.rs`), `Application/cache.rs` (`publish` mit Lade-Fakten), `Application/load.rs`, `Api/mod.rs` (Reihenfolge in `filter_snv_data`), `Domain/SnvLoad.rs` (Block der Lade-Fakten), `Application/settings.rs` und `cache_policy.rs` (`state.ttl_minutes`), `docs/development/architecture.md`, Doku zu Konfiguration und Architektur, Tests unter `tests/implementation/`.

## Abnahme

Die Abschlusskriterien von `TASK-038`.
