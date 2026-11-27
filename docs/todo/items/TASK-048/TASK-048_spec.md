# TASK-048 — Spec

Aktueller Stand der Anforderung. Die Wege dorthin stehen in den Notizen.

## Was und warum

Heute gibt es drei getrennte Caches (SNV-, Filterergebnis- und Tabellenansicht-Cache) mit je eigener Sperre, Sitzungsliste, Eigentümerprüfung und Lebensdauer. Sie werden zu einem Sitzungs-Cache: eine Map `session_id → Eintrag`, der Eintrag mit den Teilcaches `raw`, `filtered`, `table_view`. So gehören alle Teile klar zu einer Sitzung, ein neues Laden räumt die abhängigen Teile in einem Schritt weg, Regeln wie R-CACHE-3 stehen an einer Stelle, und `TASK-038` kann den Teilcache `state` ergänzen und mit dem Filterergebnis gemeinsam veröffentlichen.

## Verhalten

- Ein Eintrag je `session_id`, ein Eigentümer (`user_id`); jeder Zugriff prüft ihn einmal im Kern (R-SEC-3). Nur ein Laden legt einen Eintrag an.
- Jeder Teilcache hält höchstens einen Wert je Sitzung, mit eigenem Zeitstempel. Der Eintrag hat den Sitzungs-Zeitstempel.
- Lesen und erfolgreiches Schreiben erneuern den Zeitstempel des Teilcaches und den der Sitzung. Jeder Zugriff räumt zuerst ab.
- Ablauf des Sitzungs-Timers löscht den ganzen Eintrag, außer ein Laden läuft. Ablauf eines Teilcache-Timers löscht nur ihn. Ein Teilcache mit `session` läuft nie allein ab. Läuft `raw` ab, gehen `filtered` und `table_view` mit.
- Ein neues Laden ersetzt `raw` und löscht die anderen Teilcaches im selben Schritt. Ein Schreibzugriff mit einer anderen Generation als der aktuellen von `raw` wird verworfen.
- Ein Ladeticket bekommt eine Startzeit und gilt nach dem Sitzungs-Timer als tot: es hält den Eintrag nicht am Leben und zählt nicht als laufender Ladevorgang (`TASK-039` liest es).
- Begrenzung der Sitzungszahl (`max_sessions`) wie heute: verdrängt wird die am längsten unbenutzte Sitzung ohne laufendes Laden; ist keine frei, scheitert das Laden mit `503 variant_filter_cache_capacity`. Die Byte-Budgets von `filtered` und `table_view` bleiben wie heute; `raw` hat weiter kein Budget (R-CONC-4).
- `on_session_closed` löscht den Eintrag, `on_unload` alle.

## Zugriffsform (Fassade)

- Neuer Kern `SessionCache` in `Application/session_cache.rs`: eine Sperre, die Map ist privat (R-CONC-1: die Sperre nur zum Klonen von Referenzen, keine Arbeit darunter).
- Die Anwendung bekommt drei schmale Zugänge, die die bisherigen Traits behalten (`SnvCacheStore`, `FilteredResultCacheStore`, `TableViewCacheStore`); Api und Filter-Engine kennen nur den Zugang, den sie brauchen. Das Abhängigkeitsverhalten (Löschen, Generation) liegt im Kern.
- Ein Aufruf zum gleichzeitigen Veröffentlichen mehrerer Teilcaches kommt mit `TASK-038`.

## Konfiguration

- Abschnitte `session` (`ttl_minutes`, Standard 30; `max_sessions`, Standard 16), `raw`, `filtered`, `table_view` (je `ttl_minutes`, Standard `"session"`; `filtered` und `table_view` behalten `max_bytes`). Wert: ganze positive Zahl in Minuten oder `"session"`.
- Umgebungsvariablen `VARIANT_FILTER_SESSION_TTL_MINUTES`, `VARIANT_FILTER_SESSION_MAX_SESSIONS`, `VARIANT_FILTER_RAW_TTL_MINUTES`, `VARIANT_FILTER_FILTERED_TTL_MINUTES`, `VARIANT_FILTER_TABLE_VIEW_TTL_MINUTES` (Namen der Budgets wie heute, neu eingeordnet).
- Ein Teilcache-Timer länger als der Sitzungs-Timer wirkt nicht und wird beim Lesen der Einstellungen gemeldet.
- Die bisherigen Schlüssel `snv_cache.*` und `filtered_cache.*` werden nicht mehr gelesen; die Warnung nennt den neuen Schlüssel (wie bei dem entfernten `snv_cache.max_bytes`).

## Architekturregeln

Der Wortlaut ist freigegeben (Notizen, Eintrag „Vorschläge“, 2026-11-27): neue R-CACHE-6; geändert R-CACHE-3, R-SEC-3, R-CONC-4; Umbenennungen in R-CACHE-1, -2, -4, -5 und R-CONC-2 (Pfad `Application/session_cache.rs`). Er wird in `docs/development/architecture.md` zusammen mit der Umsetzung geschrieben; die „Enforced by“-Verweise ziehen mit.

## Heutiger Code (Fakten)

- `Application/cache.rs` (SNV: `SnvCacheStore`, Tickets, Generation, `prune_expired`, `evict_until_room`), `filtered_cache.rs`, `table_view_cache.rs`, `cache_policy.rs`, `settings.rs` (Schlüssel, Parser nur positive Ganzzahl).
- `lib.rs` erzeugt und verdrahtet die drei Caches; `Api/mod.rs` nutzt `owned_snv_entry` und die Stores.

## Betroffene Dateien (erwartet)

`Application/session_cache.rs` (neu), `cache.rs`, `filtered_cache.rs`, `table_view_cache.rs`, `cache_policy.rs`, `settings.rs`, `Api/mod.rs`, `lib.rs`, `docs/development/architecture.md`, `docs/techdocs/configuration.md`, `architecture.md`, `VariantFilter.config.example.json`, Tests unter `tests/implementation/unit/` (`snv_cache_sharing.rs`, `filtered_cache.rs`, `table_view_cache.rs`, `architecture_rules.rs`, neu `session_cache.rs`).

## Abnahme

Die Abschlusskriterien von `TASK-048`.
