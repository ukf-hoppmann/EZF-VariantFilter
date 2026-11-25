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

- `STORY-007` **Report the current SNV state of a session (`GET /getSnvState`)**
  - Uid: 53d28661-5b90-48f9-b299-e43a96c2bfe1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: None.
  - Goal: The UI can ask the backend what its session currently holds, so that
    a reloaded page and every browser tab show the same state: the loaded
    patients with their analyses, the variant count, the annotation names,
    the load warnings, the filter settings applied last, and whether a load is
    running. The UI keeps no copy of this state (UI rule 4). Requested by the
    UI for its story `STORY-026` (UI backlog); the UI builds against a mockup
    first and the backend follows.
  - Completion criteria: 1. `GET /getSnvState` (name open) takes no
    parameter, answers 200 in every case, and returns `status: "none"` when
    nothing is loaded or the cache has expired, otherwise `status: "loaded"`
    with `load_id`, `generation`, `patients`, `variant_count`,
    `annotation_names`, `loaded_at`, `warnings`, and `filter`.
    2. `filter` is `null` until a filter ran successfully since the last
    load; then it holds the applied `FilterSettings`, `kept_variant_count`,
    and `applied_at`. A new load resets it; a failed filter run does not
    change it.
    3. A session that holds data of another user gets 403
    `variant_filter_owner_mismatch`; no patient or variant data appears in
    diagnostic details (R-SEC-2).
    4. While a load is running the answer also carries `loading: true`, as
    far as this is possible without large effort (`TASK-039`).
    5. The interface docs, the technical docs, the manifest, and tests are
    updated in the same step, and the UI is told the final name and shape.
  - Summary: Gives the UI one call that answers "what is loaded and filtered in
    my session", so tabs and reloads stay consistent. Needs the backend to
    remember the load facts and the applied filter settings, which it does not
    do today.

- `TASK-038` **Keep the load facts and the applied filter settings in the session caches**
  - Uid: 9b4ebc31-cb56-4c39-b7f7-a613e7dfc542.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: None.
  - Goal: The SNV cache entry keeps the patients with their analysis ids and
    the warnings of the load that created it; the filtered result entry keeps
    the `FilterSettings` of the run that created it. Both are read later by
    the state endpoint. The load response stays unchanged and is built from
    the same data.
  - Completion criteria: 1. The owner has decided where the applied settings
       are kept and how the wording of R-CACHE-1 (and R-CACHE-4, if the SNV
       entry grows) changes; the architecture file is updated after that
       approval.
    2. A published SNV entry exposes patients, analysis ids, and warnings; a
       published filtered result exposes its settings, and a result of
       another load generation still counts as not found (R-CACHE-3).
    3. No copy of data records is added (R-CACHE-1); the architecture test
       still passes or is updated with the rule.
    4. Tests cover both caches, including the reset of the filter by a new
       load and the unchanged filter after a failed run.
  - Summary: Prepares the two caches so the state endpoint can read what was
    loaded and filtered. Touches a binding architecture rule, so the wording
    needs the owner's approval.

- `TASK-039` **Report a running load in the state**
  - Uid: 695f4bdf-b6c0-4635-b5b9-5b260b6a76aa.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The state tells whether a load of the session is running, so that
    other tabs can show the progress. The cache already holds the active load
    ticket; it only has no read access to it.
  - Completion criteria: 1. The SNV cache store can tell whether a load ticket
       is active for a session and which user owns it; the owner check of
       R-SEC-3 applies.
    2. The owner has decided what happens to a ticket that is never ended (a
       crashed request): such a ticket must not report `loading: true`
       forever.
    3. A test covers a running load, a finished load, an aborted load, and a
       ticket of another user.
  - Summary: Optional part of the state endpoint: shows a running load in
    other tabs. Cheap, but a ticket that is never closed must not look like a
    load that runs forever.

- `TASK-040` **Provide the state endpoint with documentation and tests**
  - Uid: 137f8e53-74d6-4614-b6bb-37590ac7c8cd.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Urgent.
  - Dependencies: `TASK-038`.
  - Goal: Declare and handle `GET /getSnvState` in `Api`, build the response
    from the two caches, and document it for the UI.
  - Completion criteria: 1. The endpoint is in the manifest and answers as
    the story's criteria 1 to 4 describe (`loading` once `TASK-039` is
    done).
    2. An entry of another user gives 403 `variant_filter_owner_mismatch`;
    an expired or missing cache gives `status: "none"`; no new entry of the
    shared error enum is needed (R-ERR-4).
    3. `docs/development/interfaces/snv-load.md` and
    `docs/techdocs/interfaces.md` describe the endpoint and the shape.
    4. API tests cover none, loaded without filter, loaded with filter, new
    load after filter, failed filter run, expired cache, and owner mismatch.
  - Summary: The visible endpoint the UI calls; builds on the cached load facts
    and filter settings.

- `STORY-008` **Check whether patients have SNV data (`POST /checkSnvAvailability`)**
  - Uid: 0c310a40-cdf7-4c91-bb6d-a3fa059e89f1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Before loading, the UI can ask for a list of patients whether each
    has an analysis with SNV data, so that nobody selects patients that make
    `POST /loadSnvData` fail with `NO_ANALYSIS_FOUND` for the whole load. The
    call only reads and changes no cache. Requested by the UI; until the
    backend delivers, the UI loads without the check.
  - Completion criteria: 1. `POST /checkSnvAvailability` (name open) takes
       `{"patient_ids": [...]}` and answers 200 with one entry per requested
       patient, in request order: `patient_id`, `has_snv_data`,
       `analysis_count`.
    2. An unknown patient id gives `has_snv_data: false`, `analysis_count: 0`.
    3. An empty list and duplicates are rejected as in `/loadSnvData`; the
       owner has decided the maximum list size.
    4. A list of about 20 patients answers fast enough for a search list; no
       cache is read or changed.
    5. The meaning of `has_snv_data` is decided and documented, and it matches
       what makes `/loadSnvData` abort.
    6. Interface docs, technical docs, manifest, and tests are updated in the
       same step.
  - Summary: Lets the UI mark patients without data before loading, instead of
    the load failing for the whole selection. Needs a new read-only database
    query and port.

- `STORY-009` **Show all loaded variants of all patients without a filter (`source=loaded`)**
  - Uid: 3b8cfafc-35d8-4fda-a618-bcae749ad2fd.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: After loading, the user sees the loaded variants of all loaded
    patients as a table before any filter ran, with a column that names the
    patient of each row, the table filter, the sort, and the pages of
    `GET /getSnvTable`. Requested by the UI for its story `STORY-025` and the
    later visualisation; the backend decides the solution.
  - Completion criteria: 1. `GET /getSnvTable` has a parameter that selects the
       source: `loaded` (all occurrences of all loaded patients, no filter)
       or `filtered` (default, today's behaviour, unchanged for existing
       callers).
    2. Both sources take the same table query (`filter=<base64>`) and answer
       the same page shape; every row names its patient, and `patient_id` is
       a built-in column for table filter and sort.
    3. `source=loaded` works right after a load, without a filter run, and
       follows the owner and generation rules (R-SEC-3, R-CACHE-3).
    4. An unknown `source` value is rejected as a bad request without a new
       error entry, unless a different message is justified (R-ERR-4).
    5. The cache rules (R-CACHE-1, R-CACHE-5) and the interface docs match
       the solution; tests cover both sources.
  - Summary: Lets the UI show the whole loaded data set for all patients
    before filtering. The open question is how a row names its patient, since
    one analysis can belong to several patients.

- `TASK-041` **Decide the row identity of the unfiltered table of all patients**
  - Uid: 39482151-80cd-4501-8cda-370e820c1538.
  - Type: Task.
  - Parent: `STORY-009`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Decide what a row of the unfiltered table is (an occurrence, or an
    occurrence together with a patient), how its patient is determined when an
    analysis belongs to several patients, and what the table view cache holds
    for it, before the source is built.
  - Completion criteria: 1. The owner has decided the row identity, the
    default order of the rows, and the behaviour for an occurrence of
    several patients.
    2. The needed changes of R-CACHE-1 and R-CACHE-5 are decided and, after
    the owner's approval, written into the architecture file.
    3. The spec of `STORY-009` states the result.
  - Summary: Decision task: the table view keeps only occurrence ids today, but
    one occurrence can belong to several patients. The answer decides how the
    unfiltered table is built.

- `TASK-042` **Serve `source=loaded` with a `patient_id` column**
  - Uid: 6e0a3296-f8ee-410b-803f-e889fb628ec2.
  - Type: Task.
  - Parent: `STORY-009`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: `TASK-041`.
  - Goal: Implement the decision: the `source` parameter, the row list of all
    loaded patients, the `patient_id` column and per-row patient in the page,
    the cache handling, docs, and tests.
  - Completion criteria: 1. The story's criteria 1 to 5 are met.
    2. A test with two patients covers the page, a table filter on
       `patient_id`, a sort, and a patient-specific row count.
    3. Switching between both sources in turn gives correct pages (the table
       view cache keeps one view per session).
  - Summary: The implementation of the unfiltered table once its row identity
    is decided.

- `STORY-010` **Run the filter without an inheritance mode**
  - Uid: 3e585735-67b9-47f4-9bc1-e7fe6cac9d00.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: A filter run with only the simple filters (genes, read depth,
    impact) and custom column filters is possible, without an inheritance
    filter. Today `mode_of_inheritance` is required and the factory always
    adds `MoiVariantFilter` or `CompHetFilter`. Requested by the UI for
    its story `STORY-025`.
  - Completion criteria: 1. `FilterSettings` accepts a value for "no
       inheritance filter" (proposed: `NONE`, the default stays `DOM`);
       existing payloads keep working.
    2. With it, the factory adds no inheritance filter, and the result is the
       index patient's variants that pass the simple and custom filters.
    3. The owner has decided what happens when a parent is named together
       with `NONE`; the validation follows and uses the existing
       `InvalidFilterBody` or `InvalidFilterRequest` entries.
    4. `filter-contract.md`, the technical docs, and tests (including the
       unchanged behaviour of `DOM`, `REC`, `COMP_HET`) are updated in the
       same step.
  - Summary: Lets the UI filter without choosing an inheritance mode, which is
    needed before family roles are set.

- `TASK-043` **Prove that the table query accepts UTF-8 base64 with umlauts**
  - Uid: 70fce2bc-63b4-4292-b53c-5efa5cb96648.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The UI now sends the table query of `GET /getSnvTable` as base64 of
    UTF-8 instead of `btoa` of Latin-1. The decoder (`decode_table_query`)
    first reads UTF-8 and falls back to Latin-1, but only the Latin-1 case has
    a test. Prove the UTF-8 case with a test and fix it if it fails.
  - Completion criteria: 1. A test sends a filter value with umlauts (and a
       character outside Latin-1) as base64 of UTF-8, with the transport
       variants the decoder accepts, and gets the value back unchanged.
    2. A test shows that a filter on such a value finds a row with that
       exact text.
    3. The module comment of `table_request.rs` and the interface docs
       describe both encodings and the rule that decides between them.
  - Summary: Confirms that umlauts in table filters arrive correctly after the
    UI's change of encoding; by reading, the decoder should already handle it.

- `TASK-044` **Decide on Unicode case-insensitive text comparison**
  - Uid: a852e7fa-1d23-4d77-8a9e-5d7fb8348e05.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Text comparison of filters is case-insensitive for ASCII only
    (`eq_ignore_ascii_case`), so a filter for `ö` does not find `Ö`. Decide
    whether to support Unicode case folding or to document the limit.
  - Completion criteria: 1. The owner has decided: Unicode case folding, or
       ASCII only with the limit documented.
    2. The comparators, the table filter, and the custom filter behave the
       same way, as the decision says.
    3. Tests cover umlaut text for equality, contains, starts-with, and
       ends-with; the filter contract states the behaviour.
  - Summary: Found while checking umlauts: case-insensitive search works for
    ASCII only. Decide whether that is acceptable for German text.
