# TASK-043 — Prüfen, dass Umlaute in der Tabellenabfrage ankommen

## State

- Goal/Status: Vorbereitet; nach dem Lesen des Decoders sollte UTF-8 schon funktionieren; der Beleg fehlt. (2026-11-25)
- Next step: Die Tests schreiben (Test zuerst); nur bei einem Fehlschlag korrigieren. (2026-11-25)
- Open:
  - Ob ein Latin-1-Inhalt, der zufällig gültiges UTF-8 ist (etwa `Ã¶`), eine Regel braucht (2026-11-25)
- Decided:
  - Test zuerst, weil der Projektinhaber einen Test als Beleg wollte (2026-11-25)
- References: `src/Api/table_request.rs`; `tests/implementation/unit/table_request.rs`; `TASK-044`

State confirmed after entry 2026-11-25 — Anfrage der Oberfläche und Codeprüfung (f4b62942c8d8)

## 2026-11-25 — Anfrage der Oberfläche und Codeprüfung

### Discussed

- Die geteilte Tabelle der Oberfläche kodiert die Tabellenabfrage als Base64 von UTF-8 (nicht `btoa` von Latin-1). Die Doku von `decode_table_query` nennt nur Latin-1 von `btoa`.
- Codeprüfung: Nach der Bereinigung des Transports werden die Bytes mit `String::from_utf8` dekodiert; nur wenn das scheitert, wird jedes Byte als ein Latin-1-Zeichen gelesen. UTF-8-Text mit Umlauten wird also als UTF-8 gelesen. Die Testdatei deckt Latin-1 ab (`Größe`), aber nicht UTF-8 mit Umlauten.
- Restunschärfe: Latin-1-Text, der zugleich gültiges UTF-8 ist (eine Folge wie `Ã¶`), wird als UTF-8 gelesen. Praktisch bedeutungslos, sobald die Oberfläche UTF-8 sendet; `btoa` kann Zeichen über 0xFF ohnehin nicht senden.
- Verwandter Befund: Der Textvergleich beachtet die Groß-/Kleinschreibung nur für ASCII, was Umlaute in Filtern betrifft (`TASK-044`).

### Decided

- Test zuerst.

### Open

- Siehe Kopf.
