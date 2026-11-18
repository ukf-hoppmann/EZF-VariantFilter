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

- `TASK-022` **Build the filter lookup data once per dataset**
  - Uid: cc895c7d-78ec-443d-9852-aa5a9eec5f65.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Awaiting confirmation.
  - Created: 2026-11-17.
  - Area: VariantFilter / Cache.
  - Priority: Normal.
  - Dependencies: `TASK-029`.
  - Goal: The lookup data that every filter request needs is built once per
    cached dataset, when the dataset is loaded (before it is published), and
    reused by all later requests of the same session, counted against the cache
    budget.
  - Completion criteria: 1. The lookups are built when the dataset is loaded, before
       `publish`, and reused by every filter request; no request builds them
       and a changed filter value does not rebuild them.
    2. They are removed with the dataset (session close, unload, eviction)
       and counted in the `CachePolicy` byte budget.
    3. No lock is held while they are built (R-CONC-1); the published entry is
       immutable, so concurrent requests need no synchronisation. A load that
       turns stale is discarded with its lookups (R-CONC-2).
    4. Filter results do not change; tests cover reuse, eviction, and a stale
       load.
    5. Every structure that a request rebuilds today is cached with the
       dataset: the variant-to-simple-variant mapping (used in the
       preparation and in the response writer), the three passes over the
       variant map (occurrence presence, candidates, parent mapping), the
       annotation-map passes for the projection and the response, and the
       distinct annotation names for the validation of custom filters
       (folds in `TASK-030`).
    6. A filter request builds none of them (test counts the builds), and the validation of a request without custom filters does
       not scan the annotations.
    7. R-CACHE-4 in docs/development/architecture.md (extended on 2026-11-18
       with the build time and the immutable entry) loses its "provisional"
       marker once 1 to 6 are verified.
  - Summary: Do the heavy preparation once when a dataset is loaded instead of on
    every filter request, for every structure a request rebuilds today; this
    also covers the validation scan of `TASK-030`.

- `TASK-023` **Run the per-variant filter pass on several threads**
  - Uid: 93be7b62-a652-4c0d-a48a-8ce60f9d6402.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-17.
  - Area: VariantFilter / Filter engine.
  - Priority: Prospective.
  - Dependencies: `TASK-025`.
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

- `TASK-024` **Estimate the size of a cache entry without building JSON**
  - Uid: 3969f1d5-52d5-4c98-945b-0cc6a7e3a590.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-17.
  - Area: VariantFilter / Cache.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Loading a dataset no longer spends seconds and gigabytes on sizing.
    The size used for the cache budget and for `cache_size_bytes` of the load
    response is determined without building JSON and once per load, instead of
    three serializations in `serialized_footprint()` called twice.
  - Completion criteria: 1. The size of a dataset is counted in one pass
       without building the JSON text (a counting writer, or a structural
       estimate), and the third serialization of both parts together is gone.
    2. It is computed once per load; the cache publication and the load
       response use the same value.
    3. `cache_size_bytes` keeps its documented meaning (serialized size of
       `raw_data` plus `variant_map`), or the owner decides a new meaning that
       is then documented; the budget and eviction behave as before on the test
       fixtures.
    4. Time and peak memory of a load are measured before and after on
       generated data at several sizes and recorded.
    5. The technical docs and the interface docs match.
  - Summary: Every load currently serializes the whole dataset to JSON several
    times only to count its bytes. This task replaces that by a cheap count.

- `TASK-030` **Check custom filter columns without scanning every annotation**
  - Uid: 2be6217a-de0d-43ec-8d93-5567e1ac3e1b.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The validation of a filter request no longer copies the name of every
    annotation of the dataset into a set. Custom filter columns are checked only
    when the request has custom filters, and by a lookup that does not touch
    every annotation. A request without custom filters pays nothing for it.
  - Completion criteria: 1. A request without custom filters does no scan of
       the annotations for the validation.
    2. A request with custom filters checks each column by a lookup that stops
       at the first annotation with that name (or by the distinct annotation
       names that the cache entry holds, see `TASK-022`); an
       unknown column still gives `UnknownColumn` (`400 invalid_filter_request`).
    3. The existing validation tests and the filter tests give the same results;
       a new test covers a request with and one without custom filters and an
       unknown column.
    4. The cost is measured before and after on generated data (before: 1.25 s
       at 50,000 index variants) and recorded.
    5. The filter contract and the technical docs match.
  - Summary: Every filter request spends about a fifth of its time copying
    millions of annotation names into a set to find about 30 distinct ones, and
    only needs the set for custom filters. This task removes that cost.
    Folded into `TASK-022` (its criterion 5 and 6); close both together.

- `TASK-031` **Remove the GET /getSnvCache stopgap and the leftovers of the former result path**
  - Uid: a553a539-0555-4a99-9689-47b8627a2267.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-18.
  - Area: VariantFilter / Cleanup.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The stopgap `GET /getSnvCache` and the code that only tests or the
    former trimmed-result path still use are removed, so the code matches
    R-CACHE-1 to R-CACHE-3.
  - Completion criteria: 1. `GET /getSnvCache` is removed from the endpoint
       list, the handler, the manifest, the test fake host, and the technical
       and interface docs (REST architecture and plugin cookbook, both
       languages).
    2. `FilterResultResponse` (Domain) is removed; if the tests still need
       the response shape, it moves into the test helpers.
    3. `FilterMain::filter_count` is removed.
    4. `annotations_for_occurrence` is removed from production code or kept
       only as a test helper; its doc comments match.
    5. The tests that use these items are updated; `cargo test` is green.
  - Summary: Four leftovers of the earlier architecture: the stopgap endpoint
    and three items that now only tests use. Removing them keeps the code and
    the docs in line with the architecture rules.

- `NEW-ui-response-fields` **Choose the per-occurrence fields of the filter response for the UI**
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Open.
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
