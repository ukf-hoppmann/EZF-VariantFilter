# Project Backlog

Active project work: open, in progress, or awaiting a project-owner decision.
Completed and rejected items are moved to `archive.md`; per-item notes and
specs live in `items/<ID>/`.

Format: Claude_Harness backlog format version 3. The rules are defined in
`docs/techdocs/interfaces.md` of the ToDo Viewer.

## Work items

- `TASK-007` **Explizite Analyseauswahl in UI und API bereitstellen**
  - Uid: 4c338274-154f-49fd-be12-3da239334804.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-07-29.
  - Area: UserApi / UI / VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-005`.
  - Goal: Den ausdrücklich temporären `analyses[0]`-Workaround durch eine
    bewusste Auswahl einer zum Patienten gehörenden Analyse ersetzen.
  - Completion criteria: Die UI kann die verfügbaren Analysen eines
    Patienten abrufen und darstellen; sie übermittelt Patient und gewählte
    Analyse gemeinsam; das Backend weist Analysen zurück, die nicht über
    `samples → sequences → seq_ana_maps` zum Patienten gehören; die
    automatische Auswahl und ihre Workaround-Warnung werden entfernt; API-,
    Zuordnungs- und UI-Tests decken erfolgreiche sowie ungültige
    Auswahlfälle ab.
  - Summary: Zurückgestellt bis zum Bau der UI; hängt unter `EPIC-004`. Noch
    nicht begonnen; `Application/load.rs::selection_warnings()` gibt
    weiterhin die `TemporaryAnalysisAutoSelection`-Warnung aus, solange die
    Analyse nicht explizit gewählt wird.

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

- `TASK-033` **Choose the per-occurrence fields of the filter response for the UI**
  - Uid: a58cde39-e449-4301-8547-a00352259617.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: UserApi / VariantFilter.
  - Priority: Normal.
  - Dependencies: `TASK-022`.
  - Goal: The fields and derived facts that the UI shows for each surviving
    occurrence (for example the MOI outcome) are decided when the UI is built
    and added to the filter response. Adding a field takes one lookup in the
    response view, not a new pass over the dataset.
  - Completion criteria: 1. The owner has named the fields and derived facts
       the UI needs per surviving occurrence.
    2. Each of them is read by lookup by occurrence id from the cached dataset
       or stored next to the id in the filter result; none needs a pass over
       the whole dataset.
    3. The response shape, the filter contract, and the technical docs match;
       a test covers each added field.
  - Summary: The UI is not built yet, so it is open which data it shows per
    variant. This task collects that decision and adds the fields cheaply once
    it is made.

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

- `STORY-007` **Aktuellen Stand der Sitzung abfragen: Was ist geladen, welcher Filter gilt?**
  - Uid: 53d28661-5b90-48f9-b299-e43a96c2bfe1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: None.
  - Goal: Die Oberfläche kann das Backend fragen, was ihre Sitzung gerade enthält,
    damit eine neu geladene Seite und jeder Browser-Tab denselben Stand
    zeigen: die geladenen Patienten mit ihren Analysen, die Zahl der
    Varianten, die Annotationsnamen, die Warnungen vom Laden, die zuletzt
    angewendeten Filtereinstellungen und ob gerade ein Ladevorgang läuft. Die
    Oberfläche hält keine Kopie dieses Stands (UI-Regel 4). Angefordert von
    der Oberfläche für ihre Story `STORY-026` (UI-Backlog); die Oberfläche
    baut zuerst gegen ein Mockup, das Backend zieht nach.
  - Completion criteria: 1. `GET /getSnvState` (Name offen) hat keinen Parameter, antwortet immer
       mit 200 und liefert `status: "none"`, wenn nichts geladen oder der
       Cache abgelaufen ist, sonst `status: "loaded"` mit `load_id`,
       `generation`, `patients`, `variant_count`, `annotation_names`,
       `loaded_at`, `warnings` und `filter`.
    2. `filter` ist `null`, bis seit dem letzten Laden ein Filter erfolgreich
       lief; danach enthält es die angewendeten `FilterSettings`,
       `kept_variant_count` und `applied_at`. Ein neues Laden setzt es
       zurück; ein fehlgeschlagener Filterlauf ändert es nicht.
    3. Hält die Sitzung Daten eines anderen Nutzers, antwortet der Endpunkt
       mit 403 `variant_filter_owner_mismatch`; in den Fehlerdetails stehen
       keine Patienten- oder Variantendaten (R-SEC-2).
    4. Läuft gerade ein Ladevorgang, enthält die Antwort zusätzlich
       `loading: true`, soweit das ohne großen Aufwand möglich ist
       (`TASK-039`).
    5. Schnittstellen-Doku, technische Doku, Manifest und Tests sind im
       selben Schritt aktualisiert, und die Oberfläche kennt den endgültigen
       Namen und die Form der Antwort.
  - Summary: Gibt der Oberfläche einen Aufruf, der beantwortet: „Was ist in meiner
    Sitzung geladen und gefiltert?“ – damit Tabs und Neuladen übereinstimmen.
    Dafür muss sich das Backend merken, was geladen und welcher Filter
    angewendet wurde; das tut es heute nicht.

- `TASK-038` **Sitzung merkt sich, was geladen wurde und welcher Filter gilt**
  - Uid: 9b4ebc31-cb56-4c39-b7f7-a613e7dfc542.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: `TASK-048`.
  - Goal: Der Sitzungs-Cache (`TASK-048`) bekommt den Teilcache `state`. Er hält die
    kleinen Fakten, die der Endpunkt für den Sitzungsstand später liest: die
    Patienten mit ihren Analyse-IDs und die Warnungen des Ladevorgangs, der den
    Datensatz erzeugt hat, sowie die zuletzt angewendeten `FilterSettings` mit
    der Zahl der behaltenen Varianten und dem Zeitpunkt. Die Antwort beim Laden
    bleibt unverändert und wird aus denselben Daten gebaut.
  - Completion criteria: 1. Der Projektinhaber hat den Wortlaut für `state` freigegeben (Ergänzung
       von R-CACHE-6, Konfigurationsschlüssel `state.ttl_minutes` mit Standard
       `session`); die Architekturdatei ist nach seiner Freigabe angepasst.
    2. Beim Laden wird `state` im selben Schritt wie `raw` veröffentlicht und
       stellt Patienten, Analyse-IDs und Warnungen bereit. Ein neues Laden
       setzt den angewendeten Filter zurück; `state` wird mit `raw` gelöscht
       (R-CACHE-3, R-CACHE-6).
    3. Ein erfolgreicher Filterlauf veröffentlicht Filterergebnis und
       angewendeten Filter gemeinsam und erst, nachdem die Antwort gebaut ist;
       ein fehlgeschlagener Lauf ändert nichts. Der Cache bietet einen Weg
       zurück auf ungefiltert (Filter = none).
    4. Es kommen keine Kopien von Datensätzen hinzu (R-CACHE-1): `state` hält
       nur Zahlen, IDs, Namen, Zeitstempel, Warnungen und Einstellungen; der
       Architekturtest besteht weiter oder wird mit der Regel angepasst.
    5. Tests decken ab: Laden, Zurücksetzen durch ein neues Laden, unveränderten
       Filter nach einem fehlgeschlagenen Lauf, Ablauf mit eigenem Timer und mit
       `raw`, Eigentümerprüfung.
    6. Konfigurations- und Architektur-Doku nennen `state`.
  - Summary: Ergänzt den Sitzungs-Cache um den Teilcache `state`, damit der Endpunkt für den
    Sitzungsstand lesen kann, was geladen und gefiltert wurde. Erweitert eine
    verbindliche Architekturregel; der Wortlaut braucht die Freigabe des
    Projektinhabers.
- `TASK-039` **Laufenden Ladevorgang im Sitzungsstand anzeigen**
  - Uid: 695f4bdf-b6c0-4635-b5b9-5b260b6a76aa.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Der Sitzungsstand zeigt an, ob gerade ein Ladevorgang der Sitzung läuft,
    damit andere Tabs den Fortschritt anzeigen können. Der Cache kennt das
    aktive Ladeticket bereits; es fehlt nur der lesende Zugriff darauf.
  - Completion criteria: 1. Der SNV-Cache kann sagen, ob für eine Sitzung ein Ladeticket aktiv ist
       und welchem Nutzer es gehört; die Eigentümerprüfung nach R-SEC-3 gilt.
    2. Der Projektinhaber hat entschieden, was mit einem Ticket geschieht,
       das nie beendet wird (abgestürzte Anfrage): ein solches Ticket darf
       nicht für immer `loading: true` melden.
    3. Ein Test deckt einen laufenden, einen beendeten, einen abgebrochenen
       Ladevorgang und ein Ticket eines anderen Nutzers ab.
  - Summary: Optionaler Teil des Endpunkts für den Sitzungsstand: zeigt einen laufenden
    Ladevorgang in anderen Tabs. Wenig Aufwand, aber ein nie geschlossenes
    Ticket darf nicht wie ein ewig laufender Ladevorgang aussehen.

- `TASK-040` **Endpunkt für den Sitzungsstand mit Doku und Tests bereitstellen**
  - Uid: 137f8e53-74d6-4614-b6bb-37590ac7c8cd.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: `TASK-038`.
  - Goal: `GET /getSnvState` in `Api` deklarieren und behandeln, die Antwort aus den
    beiden Caches bauen und für die Oberfläche dokumentieren.
  - Completion criteria: 1. Der Endpunkt steht im Manifest und antwortet, wie es die Kriterien 1 bis
       4 der Story beschreiben (`loading`, sobald `TASK-039` erledigt ist).
    2. Ein Eintrag eines anderen Nutzers ergibt 403
       `variant_filter_owner_mismatch`; ein abgelaufener oder fehlender Cache
       ergibt `status: "none"`; ein neuer Eintrag im gemeinsamen Fehler-Enum
       ist nicht nötig (R-ERR-4).
    3. `docs/development/interfaces/snv-load.md` und
       `docs/techdocs/interfaces.md` beschreiben den Endpunkt und die Form
       der Antwort.
    4. API-Tests decken ab: nichts geladen, geladen ohne Filter, geladen mit
       Filter, neues Laden nach Filter, fehlgeschlagener Filterlauf,
       abgelaufener Cache und fremder Nutzer.
  - Summary: Der sichtbare Endpunkt, den die Oberfläche aufruft; baut auf den
    gemerkten Ladefakten und Filtereinstellungen auf.

- `STORY-008` **Vor dem Laden prüfen, ob Patienten Variantendaten haben**
  - Uid: 0c310a40-cdf7-4c91-bb6d-a3fa059e89f1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Vor dem Laden kann die Oberfläche für eine Liste von Patienten fragen, ob
    jeder eine Analyse mit SNV-Daten hat. So wählt niemand Patienten, bei
    denen `POST /loadSnvData` mit `NO_ANALYSIS_FOUND` den ganzen Ladevorgang
    abbricht. Der Aufruf liest nur und ändert keinen Cache. Angefordert von
    der Oberfläche; bis das Backend liefert, lädt sie ohne Prüfung.
  - Completion criteria: 1. `POST /checkSnvAvailability` (Name offen) nimmt
       `{"patient_ids": [...]}` und antwortet mit 200 und einem Eintrag je
       angefragtem Patienten, in der Reihenfolge der Anfrage: `patient_id`,
       `has_snv_data`, `analysis_count`.
    2. Eine unbekannte Patienten-ID ergibt `has_snv_data: false` und
       `analysis_count: 0`.
    3. Eine leere Liste und Doppelte werden wie bei `/loadSnvData`
       abgelehnt; der Projektinhaber hat die Höchstzahl der Liste
       entschieden.
    4. Eine Liste von etwa 20 Patienten antwortet schnell genug für eine
       Suchliste; kein Cache wird gelesen oder geändert.
    5. Die Bedeutung von `has_snv_data` ist entschieden und dokumentiert und
       passt dazu, was `/loadSnvData` abbrechen lässt.
    6. Schnittstellen-Doku, technische Doku, Manifest und Tests sind im
       selben Schritt aktualisiert.
  - Summary: Die Oberfläche kann Patienten ohne Daten schon vor dem Laden markieren,
    statt dass das Laden für die ganze Auswahl scheitert. Braucht eine neue,
    nur lesende Datenbankabfrage.

- `STORY-009` **Geladene Varianten aller Patienten ohne Filter in der Tabelle anzeigen**
  - Uid: 3b8cfafc-35d8-4fda-a618-bcae749ad2fd.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Nach dem Laden sieht man die geladenen Varianten aller geladenen Patienten
    als Tabelle, bevor ein Filter lief – je Variante eine Zeile mit den
    allgemeinen Annotationen und den spezifischen je Patient, sowie
    Tabellenfilter, Sortierung und Seiten wie bei `GET /getSnvTable`. Angefordert von der Oberfläche für ihre Story
    `STORY-025` und die spätere Visualisierung; die Lösung legt das Backend
    fest.
  - Completion criteria: 1. `GET /getSnvTable` bestimmt die Quelle aus dem Sitzungsstand und nennt
       sie in der Antwort (`source`): `loaded`, wenn die Filtersettings der
       Sitzung null sind (alle geladenen Varianten aller geladenen
       Patienten, ohne Filter), sonst `filtered`. Es gibt keinen
       Request-Parameter für die Quelle.
    2. Beide Quellen nehmen dieselbe Tabellenabfrage (`filter=<base64>`) und
       antworten in derselben Seitenform: eine Zeile je Variante mit
       allgemeinen und patientenspezifischen Annotationen; Tabellenfilter und
       Sortierung sprechen Spalten über Gruppe, Patient und Namen an.
    3. `loaded` funktioniert direkt nach dem Laden ohne Filterlauf und
       folgt den Regeln für Eigentümer und Generation (R-SEC-3, R-CACHE-3).
    4. Filtersettings = null sind der Rückfall, wenn keine Settings
       mitgeliefert werden, und setzen die Sitzung auf `loaded` zurück.
    5. Die Cache-Regeln (R-CACHE-1, R-CACHE-5) und die Schnittstellen-Doku
       passen zur Lösung; Tests decken beide Quellen ab.
  - Summary: Die Oberfläche kann den ganzen geladenen Datenbestand aller Patienten vor
    dem Filtern zeigen; gefiltert und ungefiltert kommen in derselben Form
    in dieselbe Tabelle. Offen ist, ob eine Zeile eine Variante mit den
    Annotationen je Patient ist.

- `TASK-042` **Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante**
  - Uid: 6e0a3296-f8ee-410b-803f-e889fb628ec2.
  - Type: Task.
  - Parent: `STORY-009`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: `TASK-041`, `TASK-038`, `TASK-045`.
  - Goal: Die Entscheidungen aus `TASK-041` umsetzen (Spec von `STORY-009`): die
    Quelle aus dem Sitzungsstand mit dem Feld `source` in der bestehenden
    Seitenantwort, die Zeile je Variante mit allgemeinen und
    patientenspezifischen Annotationen, die Standardreihenfolge, die
    Spaltenschlüssel aus Gruppe, Patient und Name, die Tabellensicht nach
    R-CACHE-5, Doku und Tests.
  - Completion criteria: 1. Die Kriterien 1 bis 5 der Story sind erfüllt.
    2. Ein Test mit zwei Patienten deckt die Seite, einen Tabellenfilter auf
       eine spezifische Spalte eines Patienten, eine Sortierung und die
       Standardreihenfolge ab.
    3. Der Wechsel zwischen beiden Quellen liefert nacheinander richtige
       Seiten (der Cache der Tabellensicht hält eine Sicht je Sitzung).
  - Summary: Die Umsetzung der ungefilterten Tabelle; alle Entscheidungen dafür
    stehen in der Spec von `STORY-009`.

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

- `STORY-011` **Datenhaltung: gemeinsame und patientenindividuelle Annotationen sauber getrennt halten**
  - Uid: 0be7448d-af5d-4e1a-add4-cd663516d564.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Klären und absichern, wie die geladenen Annotationen im Rohdatenmodell
    liegen: Gemeinsame Annotationen (OMIM, ICD-10, gnomAD) sind für eine
    Variante bei allen Patienten gleich und liegen nur einmal vor;
    patientenindividuelle Annotationen (Zygosität, Lesetiefe) unterscheiden
    sich je Patient und müssen immer dem richtigen Patienten zugeordnet
    bleiben, im geladenen Bestand wie in der gefilterten Liste. Eine
    Vermischung wäre ein gravierender fachlicher Fehler.
  - Completion criteria: 1. Der heutige Aufbau ist mit dem echten Schema und Beispieldaten der
       MolgenDB belegt (Annotationen als geteilte Datensätze, Zuordnung über
       `annotation_maps` zu Vorkommen), nicht nur aus dem Code gefolgert.
    2. Der Projektinhaber hat entschieden, ob das Rohmodell (`SnvRawData`,
       `VariantMap`, `SnvLookups`) die Trennung ausreichend trägt oder ob eine
       eigene Sicht (gemeinsam je Variante, individuell je Patient) nötig ist.
    3. Tests belegen, dass individuelle Annotationen von Index und Eltern nie
       vermischt werden, bei der Filterung und in der Antwort.
    4. Die Annahme „eine Analyse gehört genau einem Patienten“ ist beim Laden
       geprüft oder bewusst dokumentiert.
    5. Folgeaufgaben sind angelegt oder die Story ist ohne Änderung
       abgeschlossen.
  - Summary: Die Annotationen einer Variante sind teils für alle Patienten gleich und
    teils je Patient verschieden (Zygosität, Lesetiefe). Hier wird geklärt und
    abgesichert, dass beides sauber getrennt bleibt.

- `TASK-045` **Beim Laden festlegen, welche Annotationen patientenspezifisch sind**
  - Uid: cac48be9-48dc-4a19-9e2c-7926f4932247.
  - Type: Task.
  - Parent: `STORY-011`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-26.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Beim Laden wird jede Annotation als patientenspezifisch (zum Beispiel
    Zygosität, Lesetiefe) oder allgemein eingeordnet. Welche Namen
    spezifisch sind, steht in der Konfiguration; alles andere ist allgemein.
    So lassen sich beide Teile ändern, ohne den Code zu ändern. Damit kann
    eine Zeile eine Variante mit ihren allgemeinen Annotationen und den
    spezifischen Annotationen je Patient sein.
  - Completion criteria: 1. Die Konfiguration (`VariantFilter.config.json`) nennt die
       patientenspezifischen Annotationsnamen als Pflichteintrag; fehlt er
       oder ist er leer, wird ein Konfigurationsfehler gemeldet. Vorlage und
       `configuration.md` sind angepasst.
    2. Das Laden ordnet jede Annotation danach ein; spezifische Annotationen
       bleiben je Patient getrennt, allgemeine stehen je Variante einmal.
    3. Zwei verschiedene Werte gleichen Namens an einem Vorkommen werden als
       Datenfehler gemeldet. Allgemeine Annotationen kommen über eine eigene
       Lookup-Map je Variante (nur Ids, beim Laden gebaut, R-CACHE-4); weichen
       Patienten voneinander ab, geht eine Warnung an die UI. Beides ist
       getestet.
    4. Der Rohcache bleibt unverändert; Doku und Tests decken die Einordnung
       ab.
  - Summary: Eine Liste in der Konfiguration sagt, welche Annotationen je Patient
    verschieden sind; der Rest gilt als allgemein und steht je Variante nur
    einmal.

- `TASK-046` **Ladefehler, wenn eine Analyse mehreren Patienten gehört**
  - Uid: 3cf7d928-482c-4178-a702-d30e9c4db4b6.
  - Type: Task.
  - Parent: `STORY-011`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-26.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Gehört eine geladene Analyse über `seq_ana_maps → sequences → samples`
    mehr als einem Patienten, bricht das Laden mit einem Fehler an die UI ab
    und liefert keine Daten aus. Heute ordnet `Dataset::try_from_raw_data`
    das Vorkommen still allen Patienten der Analyse zu.
  - Completion criteria: 1. Eine geteilte Analyse führt zu einem Ladefehler mit eigenem Schlüssel im
       gemeinsamen Fehler-Enum (R-ERR), der die Analyse und ihre Patienten
       nennt; es wird kein Cache-Eintrag veröffentlicht.
    2. Ein Test mit zwei Patienten an einer Analyse belegt den Fehler; die
       bestehenden Ladetests bleiben grün.
    3. Fehler-Doku und Schnittstellen-Doku nennen den Fall.
  - Summary: Die Annahme „eine Analyse, ein Patient“ wird beim Laden geprüft;
    ein Verstoß ist ein Fehler statt einer stillen Vermischung.

- `TASK-047` **Automatische Analyseauswahl: die neueste nach `created_at`**
  - Uid: 93af0004-1102-4187-aa99-b79aa5af4e6b.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-26.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Bis zur expliziten Auswahl (`TASK-007`) wählt das Lade-SQL je Patient die
    neueste Analyse nach `analyses.created_at` statt der kleinsten GUID,
    damit die Wahl vorhersagbar ist.
  - Completion criteria: 1. `sql/snv_loaded.sql` sortiert nach `created_at DESC`, bei Gleichstand nach
       `id`.
    2. Der Warnungstext `TemporaryAnalysisAutoSelection` bleibt als Erinnerung
       an `TASK-007`.
    3. Ein Test mit zwei Analysen eines Patienten belegt die Wahl; die Doku
       nennt die Regel.
  - Summary: Die vorübergehende Analyseauswahl nimmt die neueste statt einer
    zufälligen Analyse.

- `TASK-048` **Ein Cache je Sitzung mit Teilcaches und eigenen Timern**
  - Uid: c1327f8b-4b19-47ac-859e-d6f4664cd079.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-11-26.
  - Priority: Urgent.
  - Dependencies: None.
  - Goal: Die drei getrennten Caches (SNV-, Filterergebnis- und Tabellenansicht-Cache)
    werden zu einem Sitzungs-Cache: eine Map von Sitzungs-ID auf einen Eintrag
    mit den Teilcaches `raw`, `filtered` und `table_view`, offen für weitere
    Teilcaches (`TASK-038` ergänzt `state`). Der Sitzungs-Cache hat einen
    Leerlauf-Timer für den ganzen Eintrag (Standard 30 Minuten); läuft er ab,
    verschwindet alles. Jeder Teilcache hat zusätzlich einen eigenen Timer, der
    ihn einzeln löscht. In der Plugin-Konfiguration ist jeder Timer eine ganze
    Zahl in Minuten oder `"session"`; `"session"` bedeutet, dass der Timer des
    Sitzungs-Caches gilt. Ausgeliefert wird nur der Sitzungs-Timer mit 30
    Minuten; alle Teilcaches stehen auf `"session"`.
  - Completion criteria: 1. Der Sitzungs-Cache hält je Sitzungs-ID genau einen Eintrag mit `raw`,
       `filtered` und `table_view`; Sitzung und Eigentümer werden an einer
       Stelle geprüft (R-SEC-3).
    2. Jedes Lesen und erfolgreiche Schreiben in einen Teilcache erneuert den
       Timer dieses Teilcaches und den Sitzungs-Timer; bei Ablauf des
       Sitzungs-Timers wird der ganze Eintrag gelöscht. Eine Sitzung mit
       laufendem Ladevorgang läuft nicht ab.
    3. Jeder Teilcache (`raw`, `filtered`, `table_view`) hat einen eigenen
       Leerlauf-Timer; bei Ablauf wird nur dieser Teilcache gelöscht. Läuft
       `raw` ab, gehen die davon abhängigen Teilcaches mit; die anderen
       bleiben unberührt.
    4. Ein neues Laden ersetzt `raw` und löscht die abhängigen Teilcaches in
       einem Schritt; ein Ergebnis einer anderen Ladegeneration gilt weiter
       als nicht gefunden (R-CACHE-3).
    5. Der Datensatz wird weiter per `Arc` herausgegeben, es kommen keine
       Kopien von Datensätzen hinzu, und die Sperre wird nur zum Klonen der
       Referenz gehalten (R-CACHE-1, R-CACHE-2, R-CONC-1).
    6. Die Timer sind in der Plugin-Konfiguration (Datei und Umgebungsvariable)
       einstellbar: je eine ganze Zahl in Minuten oder `"session"`, das den
       Sitzungs-Timer übernimmt. Der Sitzungs-Timer steht auf 30 Minuten, alle
       Teilcaches auf `"session"`. Ein Teilcache-Timer länger als der
       Sitzungs-Timer wirkt nicht und wird beim Lesen der Konfiguration
       gemeldet. Der Umgang mit den bisherigen Schlüsseln (Sekunden) ist
       entschieden und dokumentiert.
    7. Der Projektinhaber hat den Wortlaut der betroffenen Architekturregeln
       (R-CACHE-1 bis R-CACHE-5, R-SEC-3) freigegeben, die Architekturdatei
       und die technische Doku sind angepasst, und die Tests der bisherigen
       drei Caches laufen gegen den Sitzungs-Cache.
  - Summary: Baut die Caches zu einem Cache je Sitzung um, mit einem Sitzungs-Timer und
    je einem einstellbaren Timer pro Teilcache. Voraussetzung, damit der Sitzungsstand
    sauber an der Sitzung hängt (`TASK-038`). Berührt mehrere verbindliche
    Architekturregeln; der Wortlaut braucht die Freigabe des Projektinhabers.
