# Project Backlog

Active project work: open, in progress, or awaiting a project-owner decision.
Completed and rejected items are moved to `archive.md`; per-item notes and
specs live in `items/<ID>/`.

Format: Claude_Harness backlog format version 3. The rules are defined in
`docs/techdocs/interfaces.md` of the ToDo Viewer.

## Work items

- `EPIC-001` **SNV-Varianten laden, cachen und filtern**
  - Uid: 91cb4df7-f1cf-4147-b085-b47a8648b366.
  - Type: Epic.
  - Status: In progress.
  - Created: 2026-07-27.
  - Area: VariantFilter / SNV.
  - Priority: Important.
  - Dependencies: None.
  - Goal: SNV-Rohdaten ausgewählter Patienten aus MolgenDB laden, pro
    Benutzer isoliert cachen, im Backend filtern und tabellarisch über die
    REST-API bereitstellen.
  - Completion criteria: Alle erforderlichen Stories sind abgeschlossen;
    SNV-Rohdaten einschließlich dynamischer Annotationen können
    benutzerisoliert geladen und gecacht werden; kombinierbare Filter werden
    vollständig im Backend ausgeführt; Ergebnisse sind vollständig und
    paginiert tabellarisch abrufbar; die SNV-Funktionalität wurde
    vollständig verifiziert.
  - Summary: Genetische SNV-Varianten sollen künftig direkt im Backend
    geladen, gecacht und gefiltert werden können, statt die Rohdaten
    unverarbeitet auszuliefern.

- `EPIC-003` **Fusionen laden und filtern**
  - Uid: 91faaa10-4f1c-42e8-93ed-1e598cb48e8a.
  - Type: Epic.
  - Status: Open.
  - Created: 2026-07-27.
  - Area: VariantFilter / Fusionen.
  - Priority: Prospective.
  - Dependencies: `STORY-001`, `STORY-002`.
  - Goal: Den bestehenden Lade-, Cache-, Filter- und Ausgabeablauf um
    genetische Fusionen erweitern.
  - Completion criteria: Fusionsdaten und Annotationen werden vollständig
    geladen; sie werden benutzerisoliert gecacht; fusionsspezifische Felder
    können typgerecht gefiltert werden; Ergebnisse sind über den bestehenden
    paginierten Tabellenvertrag abrufbar; fusionsspezifische Mapping-,
    Cache-, Filter- und API-Tests bestehen.
  - Summary: Noch nicht begonnen; im aktuellen Code gibt es noch keinerlei
    Fusionsbezug, auch keinen reservierten Platz.

- `EPIC-002` **CNVs laden und filtern**
  - Uid: caf37fc6-0eda-4014-946a-07fd3793dfce.
  - Type: Epic.
  - Status: Open.
  - Created: 2026-07-27.
  - Area: VariantFilter / CNV.
  - Priority: Prospective.
  - Dependencies: `STORY-001`, `STORY-002`.
  - Goal: Den bestehenden Lade-, Cache-, Filter- und Ausgabeablauf um Copy
    Number Variations erweitern.
  - Completion criteria: CNV-Rohdaten und Annotationen werden vollständig
    geladen; sie werden benutzerisoliert gecacht; CNV-spezifische Felder
    können typgerecht gefiltert werden; Ergebnisse sind über den bestehenden
    paginierten Tabellenvertrag abrufbar; CNV-spezifische Mapping-, Cache-,
    Filter- und API-Tests bestehen.
  - Summary: Noch nicht begonnen; ein aktiver CNV-Filter ohne geladene
    CNV-Daten wird von der Filterengine bereits als verständlicher Bad
    Request abgewiesen (reservierter Platz in `FilterSettings`).

- `STORY-004` **Mehrere Caller je Analyse auswerten**
  - Uid: d6c2cb85-bd15-47b1-a88f-26d0ffc88525.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-07-27.
  - Area: VariantFilter / Caller.
  - Priority: Prospective.
  - Dependencies: `STORY-001`, `STORY-002`.
  - Goal: Varianten anhand ihrer Nachweise durch mehrere Caller auswählen
    können, beispielsweise nur Varianten, die in mindestens X von Y
    ausgewählten Callern gefunden wurden.
  - Completion criteria: Caller und Versionen sind eindeutig adressierbar;
    die Semantik für X-von-Y-Nachweise ist festgelegt; die Platzierung beim
    Laden, Filtern oder in beiden Phasen ist anhand von Speicherbedarf,
    Wiederverwendbarkeit und Laufzeit entschieden; mehrere Caller-Vorkommen
    derselben Variante bleiben unterscheidbar; Load-, Filter- und
    API-Verhalten sowie Randfälle sind automatisiert verifiziert.
  - Summary: Noch nicht begonnen; im aktuellen Code gibt es weder einen
    Caller-Begriff in `FilterSettings` noch in den Rohdatenstrukturen.

- `STORY-003` **Stringente Gen-MOI-Prüfung vervollständigen**
  - Uid: e4f8a1a1-7e20-4ecc-8bcb-1e2fc06b6a2a.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-07-27.
  - Area: VariantFilter / Genetik.
  - Priority: Prospective.
  - Dependencies: `STORY-002`.
  - Goal: Die vorbereitete Gen-MOI-Prüfklasse mit einer fachlich validierten
    Gen-MOI-Quelle verbinden und den Stringent-Modus vollständig auswerten.
  - Completion criteria: Quelle, Gen-Schlüssel und Regeln für mehrere oder
    widersprüchliche MOIs sind festgelegt; die Prüfklasse liefert fachlich
    validierte Ergebnisse statt des Platzhalters; Stringent behandelt
    bekannte und unbekannte Gene entsprechend der festgelegten Regeln; Tests
    decken bekannte, unbekannte und mehrdeutige Gen-MOI-Ergebnisse ab.
  - Summary: `Domain/moi.rs::gene_moi_status()` liefert bewusst immer
    `not_known`, bis eine echte Gen-MOI-Quelle angebunden ist; diese Story
    ersetzt nur diesen Platzhalter.

- `TASK-016` **Cancellation in Laden und Filtern prüfen**
  - Uid: da5989d1-220a-4000-94d1-3369ee7dc945.
  - Type: Task.
  - Parent: None.
  - Status: Open.
  - Created: 2026-11-12.
  - Area: VariantFilter / Architektur / Nebenläufigkeit.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Lange Operationen (SNV-Laden, Filtern) prüfen das vom Host
    gelieferte Cancellation-Token an sicheren Stellen und brechen sauber ab,
    sodass VariantFilter die Regel R-CONC-5 in
    docs/development/architecture.md erfüllt.
  - Completion criteria: Das Token wird von handle_endpoint über Api bis in
    Application durchgereicht, ohne dass Application das SDK importiert;
    nach einem Abbruch wird kein Ergebnis veröffentlicht, ein laufender Load
    wird per abort_load beendet und die Antwort ist ein
    PluginEndpointError mit Status 499; die sicheren Prüfstellen sind in
    der Spezifikation festgelegt und durch Tests abgedeckt; cargo test läuft
    grün.
  - Summary: Abbruch-Merker des Hosts während Laden und Filtern regelmäßig
    prüfen; zurückgestellt bis zur Klärung am 24.11.

- `TASK-033` **Choose the derived fields of a table row for the UI**
  - Uid: a58cde39-e449-4301-8547-a00352259617.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-18.
  - Priority: Normal.
  - Dependencies: `TASK-022`.
  - Goal: The fields and derived facts that the UI shows in a table row
    beyond the loaded annotations (for example the MOI outcome or the read
    depth, per row or per patient) are decided and fit into the row form of
    `STORY-012`, with a type in the column catalog. Adding a field takes one
    lookup per row of a page, not a new pass over the dataset.
  - Completion criteria: 1. The owner has named the derived fields the UI
       needs per row or per patient.
    2. Each of them is read by lookup from the cached dataset or stored next
       to the id in the filter result; none needs a pass over the whole
       dataset.
    3. The row form, the column catalog, the table interface doc, and the
       technical docs match; a test covers each added field.
  - Summary: Besides the annotations, the table may show values the backend
    derives (MOI outcome, read depth). This task decides which ones and adds
    them to the table row of `STORY-012`.

- `EPIC-004` **Work to do once the UI exists**
  - Uid: aebf3062-a91d-4aed-ac06-7d969811a0ea.
  - Type: Epic.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: UserApi / UI / VariantFilter.
  - Priority: Prospective.
  - Dependencies: `TASK-010`.
  - Goal: Collect the decisions and tasks that can only be settled when the UI
    is built and tested against the backend: the choice of analysis, the
    fields shown per occurrence, and the behaviour of compound-heterozygous
    pairs under the table filter and sort.
  - Completion criteria: 1. Every required child is completed.
    2. The UI and the backend have been tried together on real data and no
       decision left over from the backend phase is open.
  - Summary: Parking place for everything that waits for the UI, so that the
    backend epics are not held open by it.

- `TASK-035` **Decide how COMP_HET pairs behave under the table filter and sort**
  - Uid: e6d0f29d-8705-4984-bafa-ffa596619c38.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: UserApi / VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-010`.
  - Goal: A table filter or sort acts on single occurrences, while an accepted
    COMP_HET pair contains two variants. It is decided, with the UI at hand,
    whether the two stay together (shown next to each other, kept or dropped
    together) or are treated as independent rows, and the table view
    implements that decision.
  - Completion criteria: 1. The owner has decided how a pair is shown, filtered,
       and sorted in the table.
    2. The table view follows the decision; the partner of a pair is available
       to it (see `TASK-033`).
    3. A test covers a pair where the table filter matches only one of the two
       variants, and a sort that would separate them.
    4. The filter contract and the technical docs state the behaviour.
  - Summary: Left open on purpose: the filter result keeps both variants of an
    accepted pair, but the table layer was designed for single rows. Decide it
    when the UI shows pairs.

- `TASK-036` **Debounce the table filter input in the UI**
  - Uid: 30ef9e97-5d9f-4614-9c9d-ddc9b17432ff.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: UI.
  - Priority: Normal.
  - Dependencies: `TASK-010`.
  - Goal: AG Grid sends the complete filter model on every change, so typing
    several column filters in a row would send one request each. The UI waits
    a short moment after the last change before it asks the backend.
  - Completion criteria: 1. Several filter changes within the waiting time
       give one request to the table endpoint.
    2. A change after the waiting time gives a new request; the table view of
       the earlier request is replaced on the backend (one per user).
    3. The waiting time is a named constant of the UI.
  - Summary: Saves requests while a user types filters. The backend keeps only
    the latest table view, so skipped requests cost nothing there.

- `TASK-037` **Validate how MolgenDB stores gene names for the gene list comparison**
  - Uid: e869a630-cf82-494b-9403-88bae20e0cf0.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-19.
  - Area: VariantFilter / Genetik.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Gene lists are compared as the intersection of both value lists
    (decision of 2026-07-27). Before the plugin goes into production, the real
    storage form of gene names in MolgenDB is known and the comparison is
    checked against it.
  - Completion criteria: 1. The storage form of gene names (one name or a
       list, separator, case, aliases) is established from real data and
       written down.
    2. The gene list comparison matches the established form, or the
       difference is recorded as a decision with its reason.
    3. Tests cover the established form.
  - Summary: Closes an open point from the gene list comparison of
    `STORY-002`: the comparison was built on an assumption about how gene
    names are stored, and that assumption has not been checked against
    MolgenDB yet.
- `STORY-010` **Filtern ohne Vererbungsmodus**
  - Uid: 3e585735-67b9-47f4-9bc1-e7fe6cac9d00.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Ein Filterlauf nur mit den einfachen Filtern (Gene, Lesetiefe, Impact) und
    eigenen Spaltenfiltern ist möglich, ohne Vererbungsfilter. Heute ist
    `mode_of_inheritance` Pflicht, und die Factory hängt immer
    `MoiVariantFilter` oder `CompHetFilter` an. Angefordert von der
    Oberfläche für ihre Story `STORY-025`.
  - Completion criteria: 1. `FilterSettings` akzeptiert einen Wert für „kein Vererbungsfilter“
       (Vorschlag: `NONE`, der Standard bleibt `DOM`); bestehende Anfragen
       funktionieren weiter.
    2. Damit hängt die Factory keinen Vererbungsfilter an, und das Ergebnis
       sind die Varianten des Index-Patienten, die die einfachen und die
       eigenen Filter bestehen.
    3. Der Projektinhaber hat entschieden, was passiert, wenn zu `NONE` ein
       Elternteil angegeben wird; die Validierung folgt dem und nutzt die
       vorhandenen Einträge `InvalidFilterBody` oder `InvalidFilterRequest`.
    4. `filter-contract.md`, die technische Doku und Tests (auch zum
       unveränderten Verhalten von `DOM`, `REC`, `COMP_HET`) sind im selben
       Schritt aktualisiert.
  - Summary: Die Oberfläche kann filtern, ohne einen Vererbungsmodus zu wählen. Das
    braucht sie, bevor die Familienrollen gesetzt sind.

- `STORY-012` **Datendesign der Variantentabelle: eine Zeile je Variante, gemeinsame und patientenindividuelle Annotationen**
  - Uid: 11baea6b-f3be-4d52-b418-8b35b8ed7294.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-12-14.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Ein festgelegtes Datendesign für die Variantentabelle der UI: eine
    Zeile je Variante, die Annotationen getrennt in gemeinsame (für alle
    Patienten gültig, einmal je Zeile) und patientenindividuelle (je
    Patient), so aufgebaut, dass AG Grid damit direkt filtern, sortieren und
    Spalten bilden kann. Es ist die gemeinsame Grundlage für alle Endpunkte,
    die Tabellenzeilen ausliefern; deren Umbau folgt als Tasks dieser Story.
  - Completion criteria: 1. Die Zeilenform ist in einer Interface-Doku festgelegt: Kennung der
       Zeile, Variantenfelder, gemeinsame und patientenindividuelle
       Annotationen, Behandlung abweichender gemeinsamer Werte und fehlender
       Patienten.
    2. Festgelegt ist, wie die UI die Spalten kennt (Name, Gruppe, Patient,
       Datentyp) und wie die Spaltenschlüssel der Zeile zu Filter- und
       Sortiermodell von AG Grid passen.
    3. Der Projektinhaber hat die Form bestätigt.
    4. Für jeden Endpunkt, der Tabellenzeilen ausliefert, gibt es einen Task
       unter dieser Story, der ihn auf die Form umstellt; alle sind
       abgeschlossen, mit Tests und aktualisierter Doku.
  - Summary: Die Tabelle der UI soll je Variante eine Zeile zeigen, mit den
    gemeinsamen Annotationen einmal und den individuellen je Patient. Heute
    liefern die Endpunkte Rohdaten je Vorkommen; hier wird die Form
    festgelegt, mit der die Tabelle arbeitet.

- `TASK-052` **Spaltendefinition der Variantentabelle ausliefern (`GET /getSnvColumns`)**
  - Uid: ad469d28-1d4f-42b8-aff0-ba93a6c63f19.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-12-14.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Ein neuer Endpunkt `GET /getSnvColumns` liefert die
    Spaltendefinition des geladenen Bestands der Sitzung mit seiner
    Ladegeneration: je Spalte Pfad, Gruppe, Anzeigename, Typ und bei `enum`
    die möglichen Werte, wie in der Spec von `STORY-012` festgelegt. Die
    Definition wird einmal beim Laden gebaut und mit dem Datensatz gehalten.
  - Completion criteria: 1. `GET /getSnvColumns` ist im Manifest deklariert und liefert
       `{ generation, columns }` in der Form der Spec.
    2. Die Definition enthält alle Spalten des geladenen Bestands
       (Variantenfelder, gemeinsame Annotationen, je Patient die
       individuellen) in der festgelegten Reihenfolge, auch solche ohne Wert
       auf einer Seite.
    3. Sie wird beim Laden gebaut und gehört zum `raw`-Eintrag (R-CACHE-4);
       eine Anfrage baut nichts.
    4. Ohne geladenen Bestand, bei fremdem Besitzer und bei Abbruch antwortet
       der Endpunkt mit den vorhandenen Fehlereinträgen.
    5. Interface-Doku, technische Doku und Tests sind im selben Schritt
       aktualisiert.
  - Summary: Die UI erfährt hier einmal je Ladevorgang, welche Spalten die
    Tabelle hat, wie sie heißen und welchen Typ sie haben, damit AG Grid
    passende Filter anbieten kann.

- `TASK-053` **Tabellenseite in Zeilenform ausliefern (`GET /getSnvTable`)**
  - Uid: 9339e940-9283-4f89-a376-a3f68c7a348b.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-12-14.
  - Priority: Important.
  - Dependencies: `TASK-052`.
  - Goal: `GET /getSnvTable` liefert die Zeilen einer Seite in der
    Zeilenform von `STORY-012` (`variant`, `general` als Listen,
    `specific` je Patient, typisierte Werte) statt `raw_data`, dazu die
    Ladegeneration; die Tabellenabfrage benennt Spalten mit ihrem Pfad
    statt der Schlüssel mit `:`.
  - Completion criteria: 1. Die Antwort enthält `source`, `total`, `offset`, `generation` und
       `rows` in Tabellenreihenfolge in der Form der Spec; `raw_data` und
       `variant_ids` entfallen.
    2. Werte sind typisiert, wo das Backend den Typ kennt, und stimmen mit
       dem Typ der Spaltendefinition überein; sonst Text.
    3. Sortierung und Filter der Tabellenabfrage nehmen den Pfad einer
       Spalte; die Schlüssel mit `:` werden nicht mehr angenommen; ein
       unbekannter Pfad ist `InvalidTableQuery`.
    4. Zeilen werden je Seite per Lookup aus dem Datensatz gelesen
       (R-CACHE-1, R-CACHE-4, R-CACHE-5).
    5. Tests belegen die Trennung von gemeinsamen und individuellen Werten
       je Patient, die Vereinigung abweichender gemeinsamer Werte und die
       fehlenden Schlüssel von Patienten ohne die Variante; Interface-Doku
       und technische Doku sind aktualisiert.
  - Summary: Die Tabelle bekommt je Variante eine Zeile mit den gemeinsamen
    Annotationen einmal und den individuellen je Patient, in einer Form,
    die AG Grid direkt verwenden kann.

- `TASK-054` **`POST /filterSnvData` meldet nur noch das Ergebnis, ohne Zeilen**
  - Uid: 04f4fca5-5c08-40b4-a331-e63e3e1ad9cf.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-12-14.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: `POST /filterSnvData` wendet den Filter an (oder setzt ihn mit
    `null` zurück) und antwortet nur mit der Rückmeldung (Quelle, Anzahl
    der verbleibenden Varianten, Ladegeneration), ohne `raw_data`. Zeilen
    liefert allein `GET /getSnvTable`.
  - Completion criteria: 1. Die Antwort enthält keine Datensätze mehr; ihre Felder sind in der
       Interface-Doku festgelegt.
    2. Das Filtern, das Zurücksetzen und die Fehlerfälle verhalten sich
       sonst unverändert.
    3. Nicht mehr gebrauchter Code für das Schreiben der Datensätze in der
       Filterantwort ist entfernt, soweit ihn sonst niemand nutzt.
    4. Filtervertrag, technische Doku und Tests sind aktualisiert.
  - Summary: Filtern und Anzeigen werden sauber getrennt: Der Filter meldet
    nur, dass er fertig ist; die Tabelle holt ihre Zeilen selbst.

- `TASK-055` **Anzeigenamen der Spalten über die Konfiguration zuordnen**
  - Uid: 7713bcdb-25d0-4464-9844-948b99470e8b.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-12-14.
  - Priority: Prospective.
  - Dependencies: `TASK-052`.
  - Goal: Die Konfiguration kann einem Annotationsnamen der DB einen
    Anzeigenamen zuordnen, den `GET /getSnvColumns` als `label` liefert;
    ohne Zuordnung bleibt der Name aus der DB.
  - Completion criteria: 1. Form und Ort der Zuordnung in der Konfiguration sind mit dem
       Projektinhaber festgelegt.
    2. `label` folgt der Zuordnung; ungenutzte oder doppelte Einträge werden
       beim Einlesen der Einstellungen gemeldet.
    3. Konfigurationsdoku und Tests sind aktualisiert.
  - Summary: Später sollen Spalten lesbarere Namen bekommen können, etwa
    „Gen“ statt `hugo_symbol`, ohne den Code zu ändern.

- `TASK-043` **Prüfen, dass Umlaute in der Tabellenabfrage ankommen**
  - Uid: 70fce2bc-63b4-4292-b53c-5efa5cb96648.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Die Oberfläche sendet die Tabellenabfrage von `GET /getSnvTable` jetzt als
    Base64 von UTF-8 statt als `btoa` von Latin-1. Der Decoder
    (`decode_table_query`) liest zuerst UTF-8 und fällt auf Latin-1 zurück,
    aber nur der Latin-1-Fall hat einen Test. Den UTF-8-Fall mit einem Test
    belegen und bei Fehlschlag korrigieren.
  - Completion criteria: 1. Ein Test sendet einen Filterwert mit Umlauten (und einem Zeichen
       außerhalb von Latin-1) als Base64 von UTF-8, mit den Transportformen,
       die der Decoder akzeptiert, und erhält den Wert unverändert zurück.
    2. Ein Test zeigt, dass ein Filter auf einen solchen Wert eine Zeile mit
       genau diesem Text findet.
    3. Der Modulkommentar von `table_request.rs` und die
       Schnittstellen-Doku beschreiben beide Kodierungen und die Regel, die
       zwischen ihnen entscheidet.
  - Summary: Bestätigt, dass Umlaute in Tabellenfiltern nach der Umstellung der
    Kodierung in der Oberfläche richtig ankommen; nach dem Lesen des Codes
    sollte der Decoder es schon können.

- `TASK-044` **Entscheiden: Groß-/Kleinschreibung bei Umlauten im Filter**
  - Uid: a852e7fa-1d23-4d77-8a9e-5d7fb8348e05.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Der Textvergleich der Filter ignoriert die Groß-/Kleinschreibung nur für
    ASCII (`eq_ignore_ascii_case`); ein Filter auf `ö` findet also kein `Ö`.
    Entscheiden, ob Unicode-Groß-/Kleinschreibung unterstützt oder die Grenze
    dokumentiert wird.
  - Completion criteria: 1. Der Projektinhaber hat entschieden: Unicode-Vergleich oder nur ASCII mit
       dokumentierter Grenze.
    2. Vergleichsfunktionen, Tabellenfilter und eigener Filter verhalten sich
       gleich, wie die Entscheidung es sagt.
    3. Tests decken Umlaut-Text für gleich, enthält, beginnt mit und endet
       mit ab; der Filtervertrag nennt das Verhalten.
  - Summary: Beim Prüfen der Umlaute gefunden: Die Suche ohne Beachtung der
    Groß-/Kleinschreibung gilt nur für ASCII. Entscheiden, ob das für
    deutschen Text reicht.
