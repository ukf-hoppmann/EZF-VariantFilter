# Fehler einheitlich melden — Spec

Stand: 2026-11-13. Die Entscheidungswege stehen in den Notizen dieser Story
und in den Notizen von TASK-017 (dort begann die Diskussion).

## Ziel und Anlass

Dieselbe Fehlerursache bekommt an jedem Endpunkt dieselbe Antwort.

Anlass: Ein fremder Cache-Eintrag (eine `session_id` wird unter einem anderen
Benutzer wiederverwendet) wird von `/loadSnvData` mit 403 gemeldet, von
`/getSnvCache` und `/filterSnvData` aber mit 500. Ursache ist nicht ein
einzelner Tippfehler, sondern der Aufbau: Jeder Bereich hat ein eigenes
Fehler-Enum und in `Api` einen eigenen, von Hand geschriebenen Übersetzer mit
Pauschalzweig („alles andere → 500“). Gleiche Ursachen sind mehrfach
definiert und werden unabhängig voneinander übersetzt.

## Konzept

1. Wo ein Fehler festgestellt wird, wählt der Code den passenden Schlüssel
   aus dem gemeinsamen Fehler-Enum.
2. Der Schlüssel geht unverändert zurück bis `Api`.
3. `Api` schlägt an genau einer Stelle zum Schlüssel den festen Wert nach:
   Status, Code, Text.

Der Erzeuger kennt nur den Schlüssel. Nur `Api` kennt Status, Code und den
Antworttyp des Hosts (`PluginEndpointError`). Der Host (Core mit
Plugin-System) liegt außerhalb des Scopes und bleibt unverändert.

## Regeln für das Enum

- Ort: alles in `Domain`, an einem Ort. Wird das Enum zu groß, darf es dort
  in mehrere Enums aufgeteilt werden, aber nicht an andere Orte. Auch
  technische Ursachen (Sperre kaputt, Speicher voll) liegen dort.
- Schlüssel sind fein je Ursache (z. B. „Cache gehört anderem Benutzer“),
  nicht grob je Art („kein Zugriff“). Mehrere Schlüssel dürfen denselben
  Status haben.
- Gruppieren (R-ERR-4): Ein eigener Eintrag ist nur erlaubt, wenn der
  Aufrufer eine andere Antwort braucht (anderer Status oder andere Meldung).
  Sonst wird der vorhandene Eintrag verwendet und der Unterschied steht im
  Detail. Beispiel: „Patient konnte nicht geladen werden“ und „… nicht aus
  der DB geladen“ sind ein Eintrag; „… wegen falscher PIZ“ ist ein eigener,
  weil das ein Fehler des Clients ist (4xx) und kein interner (5xx).
- Jeder Eintrag hat einen Kommentar, wann er gilt.
- Jeder neue Eintrag wird im Umsetzungsplan mit der Begründung genannt, warum
  kein vorhandener passt.
- Ein Eintrag kann eine Detailangabe mitführen (z. B. welche Einstellung
  ungültig ist). Details enthalten keine Patienten- oder Variantendaten,
  keine Tokens und keine `session_id` (R-SEC-2).
- `Domain` darf nur `std`, `serde`, `chrono`, `uuid` und ähnliche
  Bibliotheken importieren (R-LAYER-1). Fremde Fehlertypen aus anderen
  Modulen werden deshalb nicht eingebettet, sondern als Text mitgeführt.
- Detailfehler (Variante A): `FilterSettingsError` (10 Varianten) und
  `SnvModelError` (6 Varianten) werden nicht zu je eigenen Schlüsseln. Es
  gibt je einen Schlüssel „Filtereinstellungen ungültig“ und „Datenmodell
  ungültig“; das Detail reist als Angabe mit. Die Detail-Enums liegen am Ort
  des gemeinsamen Enums. Die Codes bleiben wie heute.

## Übersetzung in Api

- Genau eine Funktion für das ganze Modul: Schlüssel → Status, Code, Text.
- Kein Pauschalzweig. Ein neuer Schlüssel ohne Zeile lässt den Build
  scheitern.
- Die Übersetzer je Bereich (`load_error`, `cache_error`,
  `filtered_cache_error`, `filter_engine_error`) und direkt im Handler
  gebaute Antworten für Fehler aus `Application` entfallen.
- Fehler, die nur `Api` selbst feststellt (z. B. Body ist kein gültiges
  JSON), bleiben in `Api`; ob sie ebenfalls Schlüssel bekommen, entscheidet
  der Umsetzungsplan des ersten Tasks.

## API-Vertrag

Die bestehenden Codes bleiben die Werte der Übersetzung
(docs/techdocs/interfaces.md): `invalid_snv_request`, `missing_patient_ids`,
`duplicate_patient_ids`, `variant_filter_owner_mismatch`,
`variant_filter_cache_capacity`, `variant_filter_load_failed`,
`snv_cache_not_found`, `variant_filter_cache_failed`,
`invalid_filter_settings`, `invalid_filter_request`,
`variant_filter_result_cache_failed`,
`variant_filter_response_serialization_failed`.

Einzige beabsichtigte Änderung für Clients: fremder Cache-Eintrag liefert an
allen Endpunkten 403 `variant_filter_owner_mismatch` statt 500
(`snv_cache_owner_mismatch`, `variant_filter_cache_failed`,
`variant_filter_result_cache_failed`). An `/loadSnvData` war das vorher nicht
der Fall: Ein Benutzer, der unter der `session_id` eines anderen lud, ersetzte
dessen Eintrag mit 200; `begin_load` prüft jetzt den Besitzer (TASK-017).
Die Benutzertexte zusammengeführter Einträge (`OwnerMismatch`, `CacheCapacity`)
sind neutral formuliert; Status und Codes sind unverändert.

## Ist-Zustand (main 0e1dfe2)

Neun Fehler-Enums mit rund 45 Varianten, rund 145 Verwendungen in `src`,
20 Stellen in `src/Api/mod.rs`, die eine Fehlerantwort bauen.

| Enum | Datei | Bemerkung |
|---|---|---|
| `SnvCacheError` | `src/Application/cache.rs` | Poisoned, UnknownLoad, StaleLoad, OwnerMismatch, CapacityExceeded, EntryTooLarge, SizingFailed |
| `SnvCacheAccessError` | `src/Application/cache.rs` | Cache(..), OwnerMismatch, Serialization(..) |
| `FilteredCacheError` | `src/Application/filtered_cache.rs` | Poisoned, OwnerMismatch, CapacityExceeded, EntryTooLarge, SizingFailed |
| `SnvLoadError` | `src/Application/load.rs` | OwnerMismatch, EmptyPatientList, DuplicatePatientIds, Source, InvalidPayload, Abort, SelectionMismatch, MissingRawData, InvalidRawData, InvalidModel, Cache |
| `SnvSourceError` | `src/Application/load.rs` | QueryUnavailable, Database, InvalidResult |
| `SnvLoadReadError` | `src/Application/snvloader.rs` | DuplicatePatient, MissingResolution, InvalidPayload |
| `FilterEngineError` | `src/Application/filter_engine/mod.rs` | Settings(..), GnomadFilterUnavailable, CnvFilterUnavailable, UnknownIndexPatient, UnknownParentPatient |
| `FilterSettingsError` | `src/Application/filter_settings.rs` | 10 Detailvarianten |
| `SnvModelError` | `src/Domain/RawData.rs` | 6 Detailvarianten |

Mehrfach definiert: `OwnerMismatch` in vier Enums; `Poisoned`,
`CapacityExceeded`, `EntryTooLarge`, `SizingFailed` in beiden Cache-Enums.

Stellen des Owner-Fehlers in `src/Api/mod.rs`:

- `load_error`: `SnvLoadError::OwnerMismatch` → 403 (richtig).
- `filter_snv_data`: Vergleich `cache_entry.user_id != principal.user_id`
  direkt im Handler → 500 `snv_cache_owner_mismatch`.
- `get_snv_cache`: jeder Fehler von `current_cache_response`, auch
  `SnvCacheAccessError::OwnerMismatch` (`cache.rs:388`) → 500
  `variant_filter_cache_failed`.
- `filtered_cache_error`: `FilteredCacheError::OwnerMismatch` fällt in den
  Pauschalzweig → 500 `variant_filter_result_cache_failed`.

## Verankerung

- `docs/development/architecture.md`: R-ERR-1 neu gefasst und R-ERR-4 neu
  (beide am 2026-11-13 vom Projektinhaber freigegeben und eingetragen).
  R-ERR-1 enthält eine Übergangsklausel, bis diese Story abgeschlossen ist.
- Architekturtest in `tests/implementation/unit/architecture_rules.rs`: kein
  Fehler-Enum außerhalb des einen Orts, kein Pauschalzweig in der
  Übersetzung (letzter Task).
- Pflichtlektüre: `PluginEndpointError` wird in `architecture.md` unter
  „Required on use“ eingetragen und verweist auf die Beschreibung des
  Fehlerkonzepts; der Hook blockiert dann neuen Code mit diesem Bezeichner,
  bis die Beschreibung gelesen wurde. Die Beschreibung entsteht im ersten
  Task (Ort nach den Regeln für Schnittstellen-Dokumente).

## Zuschnitt

1. TASK-017: Enum, Übersetzung, Cache- und Owner-Fehler (liefert 403).
2. Ladefehler umstellen (`TASK-018`).
3. Filterfehler umstellen, alte Übersetzer entfernen, Architekturtest, Doku,
   Übergangsklausel entfernen (`TASK-019`).

Zwischen den Tasks bestehen alte und neue Fehler nebeneinander. Jeder Task
endet baubar und mit grünen Tests.

## Abnahme

Siehe Abschlusskriterien der Story in TODO.md.

## Umgesetzt in TASK-017

- Enum `VariantFilterError` in `src/Domain/Error.rs`, Übersetzung
  `Api::error_response` (öffentlich, damit sie aus `tests/` prüfbar ist).
- Einträge: `OwnerMismatch` (403), `CacheCapacity` (503), `SnvCacheFailed` (500
  `variant_filter_cache_failed`), `FilteredCacheFailed` (500
  `variant_filter_result_cache_failed`), `LoadFailed` (500
  `variant_filter_load_failed`), `SnvCacheNotFound` (404). Zwei Fehlereinträge
  statt einem, weil die Codes verschieden und Vertrag sind.
- Beschreibung des Fehlerkonzepts:
  `docs/development/interfaces/error-handling.md`; `PluginEndpointError` und
  `VariantFilterError` stehen unter „Required on use“.
- Fehler nur von `Api`: jetzt nur `SnvCacheNotFound`; die übrigen folgen mit
  TASK-018 und TASK-019.

## Umgesetzt in TASK-018

- Alle Ladefehler laufen über `VariantFilterError`; `SnvLoadError`,
  `SnvSourceError`, `SnvLoadReadError` und `load_error` sind entfernt. Der
  Port `SnvLoadSource`, `normalize_snv_payload` und `load_snvs_with` liefern
  `VariantFilterError`.
- Wiederverwendet: `LoadFailed` für Quelle, Payload, Abbruch, Auswahl, Rohdaten
  und Datenmodell (`SnvModelError` als Text im Detail, kein eigener Eintrag);
  `OwnerMismatch`, `SnvCacheFailed`, `CacheCapacity` unverändert durchgereicht.
- Neu (400, bestehende Codes): `InvalidLoadRequest`, `MissingPatientIds`,
  `DuplicatePatientIds`. Der Handler baut keine Fehlerantwort mehr von Hand.
- Änderung für Clients: Ein Cache-Ausfall beim Laden meldet
  `500 variant_filter_cache_failed` statt `variant_filter_load_failed`.

## Offen (für die folgenden Tasks)

- TASK-018: `SnvLoadError::Shared` ist übergangsweise; `Cache(_)` bleibt dort
  `variant_filter_load_failed`. Zu klären, ob der Ladeendpunkt bei Cache-Ausfall
  auf `variant_filter_cache_failed` wechselt (Codeänderung) oder einen eigenen
  Schlüssel behält.
- TASK-019: `plugin_cancelled` (in `lib.rs` gebaut) und `not_supported` (SDK):
  Einträge im Enum oder bewusst außerhalb; R-ERR-1 sagt „jeder Fehler“, `lib.rs`
  darf `Domain` nicht importieren.
