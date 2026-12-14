# TASK-033 — Spec: Abgeleitete Felder einer Tabellenzeile

Stand: 2026-12-14. Grundlage: Spec und Notizen von `STORY-012`.

## Was und warum

Neben den geladenen Annotationen kann die Tabelle Werte zeigen, die das Backend ableitet und der Datensatz nicht enthält, z. B. das MOI-Ergebnis einer überlebenden Variante oder die berechnete Lesetiefe. Welche, entscheidet der Projektinhaber. Ursprünglich als Felder je Vorkommen in der Filterantwort gedacht; seit `STORY-012` liefert `filterSnvData` keine Zeilen mehr, deshalb gehören sie in die Zeile von `getSnvTable` und in die Spaltendefinition von `getSnvColumns`.

## Rahmen aus STORY-012

- Zeile verschachtelt: `variant`, `general`, `specific.<patient_id>`. Abgeleitete Felder brauchen einen Platz, der zu dieser Form passt (je Zeile oder je Patient; Vorschlag: eigene Gruppe, z. B. `derived` bzw. `derived.<patient_id>`), mit passendem `path` und `group`.
- Jede abgeleitete Spalte steht in der Spaltendefinition mit `path`, `group`, `label`, `type` und bei `enum` `values`.
- Werte typisiert, wo bekannt.
- Gilt ein Wert nur bei `source: filtered` (MOI-Ergebnis), muss festgelegt werden, was bei `loaded` geliefert wird (leer) und ob die Spalte dann in der Definition steht.

## Randbedingungen

- Jeder Wert wird per Lookup aus dem Datensatz gelesen oder neben der Id im gefilterten Ergebnis gehalten (R-CACHE-1); kein Durchlauf über den ganzen Bestand je Anfrage.

## Offen

- Welche Felder (Projektinhaber).
- Name und Ort der Gruppe für abgeleitete Felder.
