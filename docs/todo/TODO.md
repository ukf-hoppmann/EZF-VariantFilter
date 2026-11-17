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
  - Parent: `STORY-001`.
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
  - Summary: Noch nicht begonnen;
    `Application/load.rs::selection_warnings()` gibt weiterhin die
    `TemporaryAnalysisAutoSelection`-Warnung aus, solange die Analyse nicht
    explizit gewählt wird.

- `TASK-010` **Paginierte Filter-API bereitstellen**
  - Uid: 7e34584f-55bf-4f24-9d3e-5ae7840264d6.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-07-27.
  - Area: UserApi / VariantFilter.
  - Priority: Prospective.
  - Dependencies: `TASK-009`, `TASK-011`.
  - Goal: Die zunächst vollständige SNV-Filterantwort später um eine
    paginierte API erweitern.
  - Completion criteria: Nur der Cache des aktuellen Benutzers wird
    verwendet; fehlende und veraltete Load-IDs werden erkannt; die Antwort
    enthält die ungefilterte Variantenform mit weniger Varianten, Gesamtzahl
    und Pagination; ein akzeptiertes COMP_HET-Paar enthält beide Varianten;
    große Ergebnisse müssen nicht als ein einzelnes JSON-Dokument übertragen
    werden; API-Tests decken Validierung, Pagination, Familienrollen und
    User-Isolation ab.
  - Summary: Noch nicht begonnen — die vollständige Filterantwort soll
    später um Offset- oder Cursor-Pagination über den bestehenden
    Filterergebnis-Cache ergänzt werden.

- `STORY-001` **SNV-Rohdaten benutzerbezogen laden und cachen**
  - Uid: 8d05df13-9f35-4d63-bf5d-199dc979e95f.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: In progress.
  - Created: 2026-07-27.
  - Area: VariantFilter / MolgenDB / Cache.
  - Priority: Important.
  - Dependencies: `TASK-011`.
  - Goal: Ein API-Nutzer kann SNV-Rohdaten für eine Liste von Patienten
    laden, wobei pro Patient zunächst genau eine Analyse in einen
    ausschließlich diesem Benutzer zugeordneten Cache übernommen wird.
  - Completion criteria: Ein Load kann mehrere Patienten enthalten; pro
    Patient wird genau ein genetischer Datensatz geladen; alle benötigten
    SNV- und Annotationsdaten werden übernommen; ein erfolgreicher Load
    ersetzt den bisherigen User-Cache atomar; fehlgeschlagene oder überholte
    Loads überschreiben keinen gültigen Cache; unterschiedliche Benutzer
    können niemals gegenseitig auf Cache-Daten zugreifen; die Cache-Größe
    ist standardmäßig unbegrenzt und optional begrenzbar.
  - Summary: Nutzer können SNV-Rohdaten mehrerer Patienten laden; die Daten
    liegen danach isoliert im eigenen Cache und werden bei einem neuen Load
    atomar ersetzt.

- `TASK-005` **SNV-Load über die REST-API bereitstellen**
  - Uid: 8fd60842-d497-4ef7-bf18-aa04a6793774.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: In progress.
  - Created: 2026-07-27.
  - Area: UserApi / VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-003`, `TASK-004`, `TASK-011`.
  - Goal: Den vollständigen patientenbezogenen SNV-Load über einen
    Backend-Endpunkt auslösen und seinen erfolgreichen Cache-Stand
    beschreiben.
  - Completion criteria: Die Anfrage enthält die spezifizierte
    Patientenauswahl; die bestehende Benutzeridentität wird an das Plugin
    weitergereicht; die Antwort enthält Load-ID, Patientenanzahl,
    Variantenanzahl, vorhandene Annotationsschlüssel, Laufzeit und
    geschätzte Cache-Größe; der Endpunkt ist bei aktiviertem Swagger-Feature
    in der OpenAPI-Beschreibung sichtbar; Request-Schema, Parameter,
    Erfolgsantwort und Fehlerantworten sind in der Swagger-UI verständlich
    dargestellt und über „Try it out“ aufrufbar; API-Integrationstests
    decken erfolgreiche, fehlerhafte und überholte Loads sowie
    Benutzerisolation ab; ein OpenAPI-/Swagger-Test prüft die
    veröffentlichte Endpunktbeschreibung.
  - Summary: Der REST-Endpunkt `POST /loadSnvData`, über den ein API-Nutzer
    den SNV-Load für ausgewählte Patienten auslöst. Wegen `TASK-006` (toter
    Abbruchpfad bei fehlender Analyse) auf „In progress“ zurückgesetzt.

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

- `TASK-006` **Toten Abbruchpfad in loadSnvData korrigieren**
  - Uid: d060cb1b-318a-433c-8294-373000e66aa0.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-09-23.
  - Area: VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-005`.
  - Goal: Bei fehlender `analysis_id` in einer Auswahl wird der SNV-Load
    sauber abgebrochen und eine „not loaded“-Antwort zurückgegeben. Aktuell
    baut `call_variant_filter_post_processing` in
    `Plugins/VariantFilter/src/Api/mod.rs` diese Antwort, verwirft sie aber,
    und die Verarbeitung läuft mit dem bereits abgebrochenen Load-Ticket
    weiter.
  - Completion criteria: Der Pfad gibt die „not loaded“-Antwort zurück und
    veröffentlicht den abgebrochenen Load nicht mehr; ein Test in
    `Plugins/VariantFilter/tests/` deckt den Fall ab.
  - Summary: Behebt einen realen Bug: Die in `TASK-001`/`TASK-005`
    spezifizierte atomare `not_loaded`-Antwort bei fehlender Analyse ist im
    aktuellen Code nicht erreichbar, weil die gebaute Antwort verworfen wird
    statt zurückgegeben zu werden.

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
  - Status: Open.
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
    3. Index-only und Trio sowie DOM und REC ändern sich nicht.
    4. Ein Implementierungstest deckt den Fall ab; die Funktionsprüfung
       `cargo test --test moi_matrix` meldet danach keine Abweichung mehr.
    5. `docs/development/interfaces/filter-contract.md` bleibt unverändert
       gültig oder wird bei Bedarf in der Duo-Zeile der COMP_HET-Tabelle
       präzisiert.
  - Summary: Ein Filterfehler bei COMP_HET im Duo: Das Flag „Erkrankung des
    Elternteils bekannt“ wird dort bisher ignoriert, sodass Paare behalten
    werden, die laut Vertrag verworfen werden müssen.

- `NEW-ifilter-refactor` **Restructure the filter engine around an IFilter trait**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Awaiting confirmation.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The filter engine in `Application/filter_engine` is built from
    independent filters behind one `IFilter` trait, created from the validated
    `FilterSettings` by a factory and run in the order of their complexity.
    Filters that decide one variant at a time are bundled into a single pass
    over the candidates; filters that need the whole set (COMP_HET) run as
    their own stage.
    New filters (for example PublicMaf, gnomAD, CNV) are added as one struct
    plus one factory line, without touching the pipeline. The observable
    behavior of `POST /filterSnvData` does not change.
  - Completion criteria: 1. Every existing filter (panel genes, lookup genes,
       read depth, impact, each custom filter, MOI) is its own type that
       implements `IFilter`; `passes_simple_filters` and the fixed call
       sequence in `run_filter` are gone.
    2. A factory builds the filter list from a validated `FilterSettings`;
       inactive filters are not created.
    3. The engine orders the filters by `complexity()` (stable for equal
       values), runs consecutive per-variant filters in one pass with
       short-circuit, runs whole-set filters as their own stage, keeps MOI
       after all simple and custom filters, and passes one shared read-only
       context to each. The result equals sequential application.
    4. The filter traits are `Send + Sync`, and the per-variant pass works on
       chunks that are processed one after the other on a single thread; the
       result does not depend on the chunk size. The chunk size is an
       environment setting (`VARIANT_FILTER_FILTER_BLOCK_SIZE`, default 4096)
       documented in `docs/techdocs/configuration.md`. This keeps a later
       parallel run possible without a redesign.
    5. The existing filter tests under `tests/filter/` and the MOI matrix
       functional check give the same results as before the change.
    6. Each filter type has an isolated implementation test; the factory, the
       ordering, the bundling, and the chunk size have their own tests.
    7. `docs/development/interfaces/filter-contract.md`, the techdocs, and
       the interface docs describe the new structure.
    8. `cargo build` and `cargo test` pass.
  - Summary: Planned refactoring of the filter engine from a fixed function
    pipeline to a list of pluggable filters, so that upcoming filters can be
    added without changing the pipeline.

- `NEW-filter-benchmark` **Benchmark the filter engine with generated trio data**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: A repeatable benchmark with generated (synthetic) trio data shows how
    setup time, filter time, and extra memory of one filter request grow with
    the number of index variants. There is no real data; the numbers are
    compared before and after the filter engine changes, not read as absolute
    values.
  - Completion criteria: 1. A generator builds a trio dataset (index, father,
       mother) with a configurable number of index variants and annotations
       per occurrence, without real patient data.
    2. An ignored test under `tests/` runs one filter request at 10,000 and
       1,000,000 index variants and prints setup time, filter time, and
       extra memory; 10,000,000 only if the memory allows it.
    3. The README of `tests/` explains how to run it.
    4. A first result for the current engine is stored in the item's notes.
  - Summary: Generated test data and a benchmark to see whether the filter
    changes really help for large variant counts.

- `NEW-filter-projection` **Filters declare the annotations they read; typed columns and allocation-free keys**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Awaiting confirmation.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: `NEW-ifilter-refactor`.
  - Goal: A filter request prepares only the annotations the active filters
    declare, only for the index candidates, in typed per-candidate columns.
    Variant matching needs no string copies. Parents are looked up only for
    candidates that reach the MOI filter. Results do not change.
  - Completion criteria: 1. `IFilter` exposes the annotation names a filter
       reads; the context materializes only those.
    2. Filters read typed values from columns; no string-keyed map lookup and
       no string clone per row and filter.
    3. `SnvKey` matching uses borrowed strings (chromosome, position, and the
       two alleles as references), without copying. The stored allele hashes
       are not used (verified: they come from an undocumented database
       column and the test fixtures set them to zero).
    4. The existing filter tests and the MOI matrix check give the same
       results; the benchmark of `NEW-filter-benchmark` shows the effect.
  - Summary: Prepare only what the active filters need instead of every
    annotation of every patient; the main saving for large datasets.

- `NEW-filter-setup-cache` **Build the filter lookup data once per dataset**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Area: VariantFilter / Cache.
  - Priority: Normal.
  - Dependencies: `NEW-filter-projection`.
  - Goal: The lookup data that every filter request needs is built once per
    cached dataset (on the first filter request) and reused by later requests
    of the same session, counted against the cache budget.
  - Completion criteria: 1. The lookups are built on the first filter request
       of a dataset and reused afterwards; a changed filter value does not
       rebuild them.
    2. They are removed with the dataset (session close, unload, eviction)
       and counted in the `CachePolicy` byte budget.
    3. No lock is held while they are built (R-CONC-1) and concurrent first
       requests build them once or without wrong results (R-CONC-2).
    4. Filter results do not change; tests cover reuse, eviction, and
       concurrent first requests.
  - Summary: Do the heavy preparation once per loaded dataset instead of on
    every filter request.

- `NEW-filter-parallel` **Run the per-variant filter pass on several threads**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Area: VariantFilter / Filter engine.
  - Priority: Prospective.
  - Dependencies: `NEW-ifilter-refactor`.
  - Goal: The chunks of the per-variant pass run in parallel on several
    threads; results stay identical to the single-thread run.
  - Completion criteria: 1. The thread count is an environment setting
       (`VARIANT_FILTER_FILTER_THREADS`, default 1 = today's behavior)
       documented in `docs/techdocs/configuration.md`; the tool (scoped threads or a plugin-owned pool) follows
       R-CONC-3 and adds no process-wide state.
    2. Results equal the single-thread run for several chunk sizes and thread
       counts.
    3. COMP_HET grouping still sees the whole set; any partial results are
       merged before the set stage.
    4. The benchmark shows the effect; cancellation is checked between chunks
       if `TASK-016` has defined the check.
  - Summary: Use several processor cores for the filter pass once the data
    sizes call for it.

- `NEW-filter-config-file` **Read the plugin settings from a configuration file**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Awaiting confirmation.
  - Area: VariantFilter / Configuration.
  - Priority: Normal.
  - Dependencies: `NEW-ifilter-refactor`.
  - Goal: The settings of the plugin (filter block size, thread count, and the
    cache limits) can be set in one configuration file, so the operator sees
    in one place what is configured. Environment variables stay as overrides,
    and the effective values are written to the log when the plugin loads.
  - Completion criteria: 1. It is verified (read-only, in the SDK) how the
       plugin finds its own directory. If the SDK offers no way, work stops and
       the owner decides (R-EXT-3).
    2. A plugin-specific file is read once when a plugin instance is created;
       the order is environment variable, then file, then default. Without a
       file the behavior is the same as today.
    3. Missing, empty, invalid, or `0` values are ignored with a log warning
       and the default applies; a file that cannot be parsed is ignored as a
       whole with a log warning.
    4. The effective values are logged once per plugin instance at load,
       without any patient data or secrets.
    5. File reading lives in an adapter; the settings types stay in
       `Application`; tests cover the order, invalid values, and a missing
       file.
    6. `docs/techdocs/configuration.md` lists every setting with file key,
       environment variable, default, and effect, and an example file exists.
  - Summary: One configuration file for the plugin settings, with environment
    variables as overrides and a log line showing what is in effect.

- `NEW-filter-result-cost` **Analyze the cost of building and delivering the filtered result**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: It is clear what the plugin does with the variants that survive a
    filter request (trimming, caching, serialization), how much time and
    memory that takes, what a change would gain, and how it would be done. The
    owner decides on the basis of this analysis; implementation tasks follow
    from the decision.
  - Completion criteria: 1. The spec describes exactly what happens from the
       cached dataset to the response of a filter request (every copy and
       conversion, including the copy of the whole dataset out of the SNV
       cache and the copies of the surviving variants), and why each step
       exists.
    2. The cost of each step is measured on generated data (time and extra
       memory at several sizes) and recorded in the notes; the benchmark of
       `NEW-filter-benchmark` is used if it exists by then.
    3. At least three ways to reduce the cost are described with their gain,
       their risk, and what they change for the REST response and the
       filtered-result cache; one is recommended.
    4. The relation to the paginated filter API (`TASK-010`) is stated.
    5. The owner's decision is recorded and the implementation is proposed as
       new items; no production code changes in this task.
  - Summary: First findings show that building and delivering the result is
    now the largest part of a filter request on generated data. This task
    explains what happens, what a change would gain, and how to do it, before
    anything is changed.
