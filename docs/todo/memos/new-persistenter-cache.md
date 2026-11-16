# NEW
Summary: Persistenter SNV-Cache als Gedankenspiel: SnvCacheStore durch Datenbank-Speicher ersetzen
Status: waiting
Topic:
Review: 2027-01-11T08:00:00Z
Mode: any

Der SNV-Cache liegt nur im Arbeitsspeicher; nach Neustart des Backends oder
Plugin-Reload müssen alle Nutzer neu laden. Das Trait `SnvCacheStore`
(`src/Application/cache.rs`) trennt die Load-Logik vom Speicher, ein
persistenter Speicher wäre also ohne Änderung der Load-Logik möglich.

Skizze aus dem früheren Guide `snv-load-api.md`:

- Eine Tabelle hält pro Session den Zustand und die aktive Generation.
- Metadaten und serialisierter Datensatz liegen pro Load-ID.
- Beim Veröffentlichen wird die aktive Generation in einer Transaktion
  umgestellt, aber nur, wenn der Load-Versuch noch aktuell ist.

Vor einer Umsetzung wären zu entscheiden: TTL, Größenlimits, Aufräumen,
Speicherformat, und ob das Plugin überhaupt eigenen Speicher haben darf
(Plugin-Platform bzw. R-EXT-2/R-API-4: Datenbankzugriff nur über die
Host-Fähigkeit). Keine Entscheidung, kein Backlog-Item.
