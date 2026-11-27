# TASK-040 — Spec

Aktueller Stand der Anforderung. Die Antwortform und der Vertrag stehen in `STORY-007_spec.md`; der Weg dorthin steht in den Notizen.

## Was und warum

`GET /getSnvState` gibt der Oberfläche den Stand der Sitzung: geladene Patienten, zuletzt angewendeter Filter, laufender Ladevorgang.

## Umsetzung

- `StateCacheStore::snapshot` (`Application/state_cache.rs`, Zugang `state`): `loading`, Datensatz-Eintrag und `state` unter einer Sperre; Eigentümerprüfung im Kern (R-SEC-3); Lesen erneuert die Timer von Sitzung, `raw` und `state`.
- `Application/session_state.rs`: baut aus dem Schnappschuss die Antwort `SnvStateResponse` (`Domain/SnvLoad.rs`).
- `Api/mod.rs`: Endpunkt `get-snv-state` im Manifest, Handler ohne Parameter; 200 immer, 403 `variant_filter_owner_mismatch` bei fremdem Nutzer.
- Doku: `docs/techdocs/interfaces.md`, `README.md`, `docs/techdocs/architecture.md`, `docs/development/interfaces/snv-load.md`.
- Tests: `tests/implementation/integration/state_endpoint.rs` (Endpunkt über den echten Lade- und Filterweg), `tests/implementation/unit/state_cache.rs` (Schnappschuss, `loading`, totes Ticket, Ablauf).

## Abnahme

Die Abschlusskriterien von `TASK-040` und `TASK-039`.
