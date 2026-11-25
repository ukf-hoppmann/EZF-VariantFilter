# STORY-010 — Filtern ohne Vererbungsmodus

## State

- Goal/Status: Aus der Anfrage der Oberfläche vorbereitet; Code geprüft, noch nicht besprochen. (2026-11-25)
- Next step: Die Form von „kein Vererbungsmodus“ und das Verhalten mit einem Elternteil entscheiden. (2026-11-25)
- Open:
  - Neuer Enum-Wert `NONE` (empfohlen) oder optionales Feld (2026-11-25)
  - `NONE` zusammen mit `paternal_uuid` oder `maternal_uuid`: mit 400 ablehnen (empfohlen) oder ignorieren (2026-11-25)
  - Bedeutung der übrigen komplexen Optionen bei `NONE` (`check_for_denovo`, `stringent`, Krankheits-Flags) (2026-11-25)
  - Was die Filterantwort je Treffer zeigt, wenn es kein MOI-Ergebnis gibt (2026-11-25)
- Decided:
  - Reihenfolge: offen; betrifft die UI-Story `STORY-025` (2026-11-25)
  - Ohne Vererbungsfilter bleibt das Ergebnis: die Varianten des Index-Patienten nach den einfachen und den eigenen Filtern (2026-11-25)
- References: Spec STORY-010_spec.md; `docs/development/interfaces/filter-contract.md`; `TASK-033`

State confirmed after entry 2026-11-25 — Anfrage der Oberfläche und Codeprüfung (1d6ed3a840ba)

## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Wunsch der Oberfläche: ein Filterlauf nur mit einfachen Filtern (Gene, Lesetiefe, Impact, eigene Spaltenfilter) und ohne Vererbungsmodus. Die Rollen Index, Vater, Mutter werden erst später in der Filtermaske gesetzt.
- Codeprüfung: `ModeOfInheritance` kennt `Dom` (Standard), `Rec`, `CompHet`; `FilterFactory::from_settings` hängt nach den einfachen und eigenen Filtern immer `MoiVariantFilter` oder `CompHetFilter` an; `run_filter_with` prüft, dass Index und ein genannter Elternteil geladen sind, und wertet nur die Index-Kandidaten aus.
- Option `NONE` als Enum-Wert: rein ergänzend, bestehende Anfragen bleiben unberührt (der Standard bleibt `DOM`), ausdrücklich in der Anfrage, die Oberfläche nannte `NONE` selbst. Option „Feld optional“: ändert, was ein fehlender Schlüssel bedeutet (heute `DOM`), eine stille Verhaltensänderung für bestehende Aufrufer. Empfehlung: `NONE`.
- Bei `NONE` haben die Familienrollen keine Funktion; ein genannter Elternteil würde stillschweigend ignoriert und verbirgt einen Fehler der Oberfläche. Empfehlung: mit dem vorhandenen Eintrag `InvalidFilterBody` oder `InvalidFilterRequest` ablehnen.
- Fakten je Treffer: Die Filterantwort kann das MOI-Ergebnis eines Treffers tragen (`TASK-033`); bei `NONE` gibt es keines, die Form muss sein Fehlen erlauben.

### Decided

- Siehe Kopf.

### Open

- Siehe Kopf.
