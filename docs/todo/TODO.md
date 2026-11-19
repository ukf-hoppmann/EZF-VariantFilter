# Project Backlog

Active project work: open, in progress, or awaiting a project-owner decision.
Completed and rejected items are moved to `archive.md`; per-item notes and
specs live in `items/<ID>/`.

Format: Claude_Harness backlog format version 2. The rules are defined in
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

- `TASK-010` **Paginierte Filter-API bereitstellen**
  - Uid: 7e34584f-55bf-4f24-9d3e-5ae7840264d6.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-07-27.
  - Area: UserApi / VariantFilter.
  - Priority: Prospective.
  - Dependencies: `TASK-009`, `TASK-011`.
  - Goal: Die zunächst vollständige SNV-Filterantwort später um eine
    paginierte API erweitern.
  - Completion criteria: 1. Das Backend liefert einen Block von Zeilen der Tabelle
       anhand von Start- und Endzeile; die Antwort enthält die Seite in der
       Form der ungefilterten Daten, die geordneten IDs der Seite und die
       Gesamtzahl. Es gibt keinen eigenen Zeilenzähler-Endpunkt.
    2. Nur der Cache des aktuellen Benutzers wird verwendet; fehlendes
       Filterergebnis, fehlende und veraltete Load-ID werden erkannt und über
       das gemeinsame Fehler-Enum gemeldet.
    3. Tabellenfilter und -sortierung wirken nur auf das Filterergebnis und
       verändern es nicht. Die Sortierung läuft nur über die Tabelle; ohne
       Sortierung gilt Chromosom, Start, Occurrence-ID.
    4. Es gibt pro Benutzer genau eine Tabellensicht aus IDs, die bei einer
       neuen Anfrage überschrieben wird; sie hält keine Records und keine
       Sortschlüssel. Mehrere Spaltenfilter werden in einem Durchlauf
       ausgewertet.
    5. Die Anfrage nutzt das bestehende Tabellenfilter-Format von
       `EZF-Backend` und `ezf-ui`.
    6. Große Ergebnisse werden seitenweise übertragen, nicht als ein einzelnes
       JSON-Dokument.
    7. Die Messung mit den generierten Trio-Daten (50.000 Index-Varianten) ist
       dokumentiert; API-, Implementierungs- und Unit-Tests decken Validierung,
       Pagination, Sortierung, Filter, Ersetzen der Sicht und
       User-Isolation ab.
  - Summary: Umgesetzt und geprüft; wartet auf die Bestätigung des Owners.
    `GET /getSnvTable` liefert Seiten des Filterergebnisses. Die Spec ist geschrieben. Die UI-Tabelle
    (AG Grid) liest Seiten per Offset aus einer Tabellensicht aus IDs, die
    aus dem Filterergebnis und dem Tabellenfilter entsteht. COMP_HET-Paare
    unter dem Tabellenfilter regelt `TASK-035`.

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

- `STORY-002` **Gecachte SNVs filtern und tabellarisch bereitstellen**
  - Uid: 99b30a6b-489f-4ab3-9567-9431b69efa44.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: In progress.
  - Created: 2026-07-27.
  - Area: VariantFilter / UserApi.
  - Priority: Important.
  - Dependencies: `STORY-001`.
  - Goal: Ein API-Nutzer kann seinen aktuellen SNV-Cache mit dem typisierten
    `FilterSettings`-Vertrag im Backend auswerten und die verbleibenden
    Varianten vollständig abrufen.
  - Completion criteria: Der REST-Vertrag verwendet `FilterSettings` statt
    eines allgemeinen AND/OR-Filterbaums; feste Simple Filter, Complex
    Filter und Custom Filter sind typisiert und validiert; ausschließlich
    der Cache des aktuellen Benutzers wird verwendet; Filterergebnisse
    ersetzen nur den aktuellen Filterergebnis-Cache; jede Prüfung
    entscheidet nur über Behalten oder Verwerfen einer Variante; ein
    akzeptiertes COMP_HET-Paar behält beide Varianten; die Antwort behält
    die ungefilterte Variantenform bei und enthält nur die verbleibenden
    Varianten als vollständige Liste; zusätzlich sind die Ergebnisse
    paginiert abrufbar.
  - Summary: Der geladene SNV-Cache eines Nutzers kann über `POST
    /filterSnvData` mit kombinierbaren Filtern (einfache Feldvergleiche,
    MOI-Logik, freie Spaltenfilter) ausgewertet werden; das Ergebnis liegt
    kurzlebig in einem eigenen Filter-Cache.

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
  - Required for parent: No.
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

- `TASK-012` **Inline-Tests im VariantFilter nach tests/ verschieben**
  - Uid: e4bf0fd7-9a0e-4ad1-b597-a8fa50176680.
  - Type: Task.
  - Parent: None.
  - Status: Open.
  - Created: 2026-09-23.
  - Area: VariantFilter.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Alle Tests des VariantFilter-Plugins liegen unter
    `Plugins/VariantFilter/tests/`, sodass sie an einem Ort auffindbar und
    ausführbar sind.
  - Completion criteria: Die Inline-Testmodule in `src/Domain/moi.rs` (27),
    `src/Application/filter_settings.rs` (15), `src/Domain/derived.rs` (5),
    `src/Application/filtered_cache.rs` (4) und `src/Api/mod.rs` (1) sind
    nach `tests/` verschoben; bei Tests privater Funktionen ist
    dokumentiert, ob sie nun über die öffentliche Schnittstelle getestet
    werden oder bewusst inline bleiben; Testanzahl und -namen stimmen
    vorher/nachher überein; `cargo test -p VariantFilter` besteht.
  - Summary: Aufräumarbeit, damit alle Tests dem bereits etablierten Muster
    in `tests/filter/` folgen, statt teils inline in den Quelldateien zu
    liegen.

- `STORY-003` **Stringente Gen-MOI-Prüfung vervollständigen**
  - Uid: e4f8a1a1-7e20-4ecc-8bcb-1e2fc06b6a2a.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: No.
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

- `TASK-020` **COMP_HET im Duo: Known-Disease-Flag des Elternteils auswerten**
  - Uid: 36e3a233-930c-46e9-98f0-c7bb15e42d2a.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-11-17.
  - Area: VariantFilter / Genetik.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Die COMP_HET-Auswertung im Duo beachtet `paternal_disease_known`
    bzw. `maternal_disease_known` des gewählten Elternteils so, wie es der
    Filtervertrag verlangt: Ein Elternteil mit bekannter Erkrankung muss
    mindestens eine der beiden Komponenten liefern.
  - Completion criteria: 1. Im Duo (Vater oder Mutter) mit gesetztem Known-Flag dieses Elternteils
       wird ein COMP_HET-Paar verworfen, wenn der Elternteil keine der beiden
       Varianten trägt, auch bei `check_for_denovo = true`.
    2. Trägt der Elternteil mindestens eine Komponente, bleibt das Ergebnis
       unverändert (Paar wird behalten, ein de-novo-Anteil nur mit
       `check_for_denovo`).
    3. Die Vererbung jeder Variante (Vater, Mutter, de novo, unbekannt) wird
       pro Lauf einmal ermittelt und nicht mehr bei jedem Paar neu
       nachgeschlagen; die Paarprüfung vergleicht nur noch diese fertigen
       Ergebnisse.
    4. Eine gemeinsame Regel prüft das Known-Flag für Duo und Trio und
       ersetzt `father_only`/`mother_only`; die Ergebnisse im Trio bleiben
       unverändert.
    5. Index-only sowie DOM und REC ändern sich nicht; die vorhandenen Tests
       laufen unverändert grün.
    6. Ein Implementierungstest deckt den Duo-Fall ab (Vater und Mutter); die
       Funktionsprüfung `cargo test --test moi_matrix` meldet danach keine
       Abweichung mehr.
    7. `docs/development/interfaces/filter-contract.md` bleibt unverändert
       gültig oder wird bei Bedarf in der Duo-Zeile der COMP_HET-Tabelle
       präzisiert; die Docs der Bausteine werden nachgeführt.
  - Summary: Ein Filterfehler bei COMP_HET im Duo: Das Flag „Erkrankung des
    Elternteils bekannt“ wird dort bisher ignoriert, sodass Paare behalten
    werden, die laut Vertrag verworfen werden müssen. Der Fehler wird mit
    einer gemeinsamen Vererbungsprüfung für Duo und Trio behoben; die
    Vererbung wird dabei pro Variante nur einmal ermittelt.

- `TASK-031` **Remove the GET /getSnvCache stopgap and the leftovers of the former result path**
  - Uid: a553a539-0555-4a99-9689-47b8627a2267.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: In progress.
  - Created: 2026-11-18.
  - Area: VariantFilter / Cleanup.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The code that only tests or the former trimmed-result path still
    use is removed, so the code matches R-CACHE-1 to R-CACHE-3. The stopgap
    `GET /getSnvCache` stays for now and is removed when the owner decides
    that it is no longer needed.
  - Completion criteria: 1. `GET /getSnvCache` is removed from the endpoint
       list, the handler, the manifest, the test fake host, and the technical
       and interface docs (REST architecture and plugin cookbook, both
       languages). Open: waits for the owner's decision.
    2. `FilterResultResponse` (Domain) is removed; the response shape lives
       in the test helpers. Done.
    3. `FilterMain::filter_count` is removed. Done.
    4. `annotations_for_occurrence` is removed from production code; the
       tests use a test helper; the doc comments match. Done.
    5. `ResolvedSettings::log_lines` and the alias `VariantFilterPlugin` are
       removed; the settings test reads `value_lines`. Done.
    6. The tests that use these items are updated; `cargo test` is green.
       Done for items 2 to 5; repeat after item 1.
  - Summary: Five leftovers of the earlier architecture that only tests used
    or nobody used are removed. The stopgap endpoint `GET /getSnvCache` still
    exists and stays until the owner decides to remove it; the task stays open
    for that.


- `TASK-033` **Choose the per-occurrence fields of the filter response for the UI**
  - Uid: a58cde39-e449-4301-8547-a00352259617.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: UserApi / VariantFilter.
  - Priority: Prospective.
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
  - Priority: Prospective.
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
  - Priority: Prospective.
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
