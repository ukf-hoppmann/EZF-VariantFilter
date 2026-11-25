# STORY-010 — Spec

Offene Punkte stehen in den Notizen; sie sind hier nicht entschieden.

## Was und warum

Die Oberfläche will einen Filterlauf nur mit den einfachen Filtern und den eigenen Spaltenfiltern, bevor Rollen und ein Vererbungsmodus gewählt sind. Heute wählt `mode_of_inheritance` immer einen Vererbungsfilter.

## Wunsch der Oberfläche

`mode_of_inheritance` optional oder der Wert `NONE`: kein Vererbungsfilter; das Ergebnis bleibt die Varianten des Index-Patienten nach den einfachen Filtern.

## Vorgeschlagene Form (zu bestätigen)

- Neuer Wert `NONE` von `ModeOfInheritance` (serialisiert `NONE`, `SCREAMING_SNAKE_CASE`); der Standard bleibt `DOM`.
- `FilterFactory::from_settings` fügt bei `NONE` keinen komplexen Filter hinzu.
- Validierung: Elternteil-IDs zusammen mit `NONE` werden abgelehnt (zu bestätigen).

## Heutiger Code (Fakten)

- `Domain/SnvFilter.rs`: `ModeOfInheritance { Dom (Standard), Rec, CompHet }`, `ComplexFilterParameter`, `FilterSettings`.
- `Application/filter_engine/factory.rs`: das `match` auf den Modus fügt immer einen Filter hinzu.
- `Application/filter_engine/mod.rs::run_filter_with`: prüft Index und Eltern, baut `PreparedDataset` für den Index, führt `FilterMain` aus.
- `Application/filter_settings.rs`: Validierung der Einstellungen.

## Randbedingungen

R-LAYER-3 (der Vertragstyp bleibt in `Domain/SnvFilter.rs`), R-ERR-4 (für die Ablehnung vorhandene Einträge wiederverwenden), `filter-contract.md` ist das verbindliche Vertragsdokument und ändert sich im selben Schritt; der Fingerprint der Einstellungen im Filter-Cache ändert sich mit dem neuen Wert ohne weitere Arbeit.

## Betroffene Dateien (erwartet)

`Domain/SnvFilter.rs`, `Application/filter_engine/factory.rs`, `Application/filter_settings.rs`, `Application/filter_engine/complex.rs` (nur wenn das Enum dort ausgewertet wird), `docs/development/interfaces/filter-contract.md`, `docs/techdocs/interfaces.md`, Tests unter `tests/functional/filters` und `tests/implementation/`.

## Abnahme

Die Abschlusskriterien von `STORY-010`.
