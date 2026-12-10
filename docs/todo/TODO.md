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
- `STORY-006` **Fehler einheitlich melden: ein Schlüssel-Enum, eine Übersetzung**
  - Uid: b89d231e-dd80-4777-a1c4-01ac4631e95d.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-13.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Dieselbe Fehlerursache bekommt an jedem Endpunkt dieselbe Antwort.
    Alle Fehler des Plugins stehen als Schlüssel in einem gemeinsamen Enum
    in Domain; wer einen Fehler feststellt, wählt den vorhandenen Schlüssel;
    Api schlägt an genau einer Stelle Status, Code und Text dazu nach.
  - Completion criteria: 1. Alle Fehler von Domain und Application sind Einträge des gemeinsamen
       Fehler-Enums an einem Ort in Domain; die bisherigen Fehler-Enums je
       Use Case sind entfernt oder dorthin überführt.
    2. Api enthält genau eine Übersetzung Schlüssel → Status, Code, Text
       ohne Pauschalzweig; die Übersetzer je Bereich sind entfernt.
    3. Ein fremder Cache-Eintrag wird an allen Endpunkten mit 403 gemeldet.
    4. Die bestehenden Codes aus docs/techdocs/interfaces.md bleiben
       erhalten; geänderte Status sind dort dokumentiert.
    5. Ein Architekturtest schlägt fehl, wenn ein Fehler-Enum außerhalb des
       einen Orts entsteht oder die Übersetzung einen Pauschalzweig hat.
    6. Die Übergangsklausel in R-ERR-1 ist entfernt.
    7. cargo test läuft grün.
  - Summary: Heute übersetzt jeder Bereich seine Fehler selbst in eine
    Antwort; dieselbe Ursache wird deshalb je Endpunkt verschieden gemeldet
    (403 oder 500). Künftig gibt es eine gemeinsame Fehlerliste und eine
    einzige Übersetzung in der API.

- `TASK-051` **Fehler mit Darstellungshinweis (`display_handling`) melden**
  - Uid: 68399720-8b48-4ad4-9dd5-b1d987f35471.
  - Type: Task.
  - Parent: `STORY-006`.
  - Required for parent: Yes.
  - Status: Awaiting confirmation.
  - Created: 2026-12-10.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Jeder Fehler des Plugins trägt einen Darstellungshinweis für die UI
    (`display_handling` aus Vertrag 12 des Plugin-SDK: Schweregrad und
    Verhalten). Die eine Übersetzung `Api::error_response` setzt ihn für
    jeden Eintrag des Fehler-Enums; eine neue Architekturregel macht das
    zur Pflicht. Die Zuordnung je Fehler steht in der Spec.
  - Completion criteria: 1. Eine Architekturregel in `docs/development/architecture.md` verlangt
       für jeden Eintrag des Fehler-Enums Schweregrad und Verhalten; ein
       Eintrag ohne diese Angabe lässt sich nicht bauen.
    2. `Api::error_response` setzt `display_handling` für alle 14
       bestehenden Einträge und die zwei neuen Einträge „Aufruf
       abgebrochen“ und „Endpunkt unbekannt“ nach der Zuordnung der Spec;
       R-ERR-1 ist entsprechend angepasst.
    3. Die Regel für neue Fehler ist dokumentiert: `transient` für Info und
       Warnung, `dismissable` für Fehler, `permanent` nur in begründeten
       Ausnahmen.
    4. Tests prüfen je Eintrag Schweregrad und Verhalten auf dem Draht
       (snake_case) und dass Status, Code und Meldungen unverändert sind.
    5. `docs/development/interfaces/error-handling.md` und
       `docs/techdocs/interfaces.md` nennen die Werte je Fehler.
    6. Alle Tests laufen.
  - Summary: Die UI erfährt bei jedem Fehler, wie ernst er ist und ob er von selbst
    verschwindet, weggeklickt werden kann oder stehen bleibt. Die meisten
    Hinweise verschwinden von selbst, Fehler sind wegklickbar, nur ein
    unbrauchbares Plugin bleibt stehen.

- `STORY-008` **Analysen eines Patienten anbieten und gezielt laden**
  - Uid: 0c310a40-cdf7-4c91-bb6d-a3fa059e89f1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Der Ladeablauf der Oberfläche wird zweistufig: Die Oberfläche wählt einen
    Patienten über `PatientSearch`, fragt das Backend nach den Analysen dieses
    Patienten (mit Hinweis, ob eine Analyse genetische Daten enthält), wählt
    eine davon (bei nur einer ist sie vorausgewählt) und lädt dann mit
    Patient und Analyse. `POST /loadSnvData` nimmt Patient und Analyse statt
    nur `patient_ids` und legt die Varianten in den Sitzungs-Cache; das
    Lesen aus dem Cache (`GET /getSnvTable`) bleibt unverändert und gehört
    zur UI-Story `STORY-025`. Damit entfallen die automatische Analysewahl
    und die Vorabprüfung über eine Patientenliste, die dieser Eintrag
    bisher vorsah. Abgestimmt mit der Oberfläche.
  - Completion criteria: 1. Ein Endpunkt zum Abfragen der Analysen eines Patienten (Name offen)
       nimmt eine Patienten-ID und antwortet mit 200 und einer Liste in
       festgelegter Reihenfolge. Je Analyse: `analysis_id`, Datum, Pipeline,
       Referenzgenom, die zugehörigen Proben zur Anzeige und `has_snv_data`.
    2. `has_snv_data` ist entschieden, dokumentiert und passt dazu, was das
       Laden dieser Analyse liefert oder abbricht. Der Aufruf liest nur und
       ändert keinen Cache.
    3. Ein Patient ohne Analysen ergibt eine leere Liste; eine ungültige
       Patienten-ID wird abgelehnt.
    4. `POST /loadSnvData` nimmt je Patient die gewählte Analyse (Form der
       Anfrage entschieden: eine Auswahl oder eine Liste von Paaren für
       mehrere Patienten) und lädt genau diese Analysen in den
       Sitzungs-Cache.
    5. Das Backend weist eine Analyse zurück, die nicht über
       `samples → sequences → seq_ana_maps` zum Patienten gehört, und
       ebenso leere Auswahl und doppelte Patienten, mit Einträgen des
       gemeinsamen Fehler-Enums.
    6. Die automatische Analysewahl (`analyses[0]`) und die Warnung
       `TEMPORARY_ANALYSIS_AUTO_SELECTION` sind entfernt. Für eine Analyse
       ohne genetische Daten ist das Verhalten beim Laden entschieden und
       getestet; der Antwortvertrag des Ladens (Patienten mit
       `analysis_id`, Sitzungsstand) bleibt erhalten oder die Änderung ist
       entschieden und dokumentiert.
    7. Die Frage, ob die bisherige Anfrage mit `patient_ids` weiter
       akzeptiert wird, ist entschieden und umgesetzt.
    8. Schnittstellen-Doku, technische Doku, Manifest und Tests (auch
       Fake-Host und der funktionale Filtertest) sind im selben Schritt
       aktualisiert.
  - Summary: Die Oberfläche sucht erst den Patienten, bekommt dessen Analysen mit dem
    Hinweis auf vorhandene genetische Daten, wählt eine aus und lädt dann
    genau diese. Ersetzt die bisherige Vorabprüfung für Patientenlisten und
    die automatische Analysewahl; braucht eine neue, nur lesende
    Datenbankabfrage und eine geänderte Ladeanfrage.

- `TASK-049` **Analysen eines Patienten abfragen (`GET /getPatientAnalyses`)**
  - Uid: f41b6a06-baed-40d3-aff7-bf87c25c3167.
  - Type: Task.
  - Parent: `STORY-008`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-12-10.
  - Priority: Important.
  - Dependencies: `TASK-051`.
  - Goal: Ein neuer, nur lesender Endpunkt `GET /getPatientAnalyses?patient_id=<uuid>`
    liefert für genau einen Patienten seine Analysen mit den Angaben, die
    die Oberfläche zur Auswahl braucht: drei Datumsfelder, Pipeline (Name,
    Version), Referenzgenom (Name), die Proben und `has_snv_data`. Die
    SQL-Abfrage liegt als eigene Datei in `sql/`. Das bestehende Laden
    bleibt unverändert. Details in der Spec.
  - Completion criteria: 1. Der Endpunkt ist im Manifest deklariert (GET, Query-Parameter
       `patient_id`, nur authentifiziert) und antwortet mit 200 und der
       Analysenliste, neueste zuerst nach `created_at`, bei Gleichstand
       nach `id`.
    2. Je Analyse: `analysis_id`, `created_at`, `start_of_analysis`,
       `date_of_report`, Pipeline-Name und -Version, Referenzgenom-Name,
       Proben (`sample_id`, `sample_type`, `tissue_type`,
       `tumor_cell_content`) und `has_snv_data`.
    3. `has_snv_data` ist genau dann wahr, wenn die Analyse mindestens eine
       Variante mit Eintrag in `simple_variants` hat.
    4. Ein Patient ohne Analysen ergibt 200 mit leerer Liste; ein fehlender
       oder ungültiger `patient_id` ergibt 4xx mit einem Eintrag des
       Fehler-Enums.
    5. Ein fehlgeschlagenes Lesen ergibt einen eigenen 5xx-Eintrag des
       Fehler-Enums mit passender Meldung und einen Logeintrag ohne
       Patientendaten.
    6. Der Aufruf ändert keinen Cache; der Demo-Modus liefert eine
       passende Analysenliste.
    7. SQL als eigene Datei in `sql/`; Tests (Unit, Fake-Host), Manifest,
       Schnittstellen-Doku und technische Doku sind aktualisiert; alle
       Tests laufen.
  - Summary: Die Oberfläche kann für einen gewählten Patienten seine Analysen abrufen,
    mit Datum, Pipeline, Referenzgenom, Proben und dem Hinweis, ob
    SNV-Daten vorliegen. Erster Schritt von STORY-008.

- `TASK-050` **Gezielt die gewählte Analyse laden (`POST /loadSnvData` mit `selections`)**
  - Uid: 7344117a-6044-496a-984b-660681772878.
  - Type: Task.
  - Parent: `STORY-008`.
  - Required for parent: Yes.
  - Status: Open.
  - Created: 2026-12-10.
  - Priority: Important.
  - Dependencies: `TASK-049`, `TASK-051`.
  - Goal: `POST /loadSnvData` nimmt `selections: [{patient_id, analysis_id}]` statt
    `patient_ids` und lädt genau diese Analysen in den Sitzungs-Cache. Das
    Backend lehnt eine Analyse ab, die nicht zum Patienten gehört oder
    keine SNV-Daten hat, ebenso leere Auswahl und doppelte Patienten. Die
    automatische Analysewahl und ihre Warnung entfallen. Details in der
    Spec.
  - Completion criteria: 1. Die Ladeanfrage hat die Form `selections: [{patient_id, analysis_id}]`;
       eine Anfrage mit `patient_ids` wird als ungültige Anfrage abgelehnt.
    2. Geladen werden genau die gewählten Analysen; `patients` der Antwort
       und der Sitzungsstand tragen die gewählte `analysis_id`.
    3. Eine Analyse, die nicht über `samples → sequences → seq_ana_maps` zum
       Patienten gehört, wird mit 4xx abgelehnt; nichts wird veröffentlicht.
    4. Eine Analyse ohne SNV-Datensatz wird mit 4xx und einem eigenen
       Eintrag des Fehler-Enums abgelehnt; nichts wird veröffentlicht.
    5. Leere Auswahl und doppelte Patienten werden wie bisher mit 4xx
       abgelehnt.
    6. Die automatische Wahl in `sql/snv_loaded.sql`, die Warnung
       `TEMPORARY_ANALYSIS_AUTO_SELECTION` und der Fall `NO_ANALYSIS_FOUND`
       sind entfernt; das Feld `status` entfällt aus der Ladeantwort; der
       übrige Antwortvertrag bleibt.
    7. Der Demo-Modus lädt die Analysen, die seine Analysenliste anbietet.
    8. Schnittstellen-Doku, technische Doku, Manifest-Beispiel und Tests
       (Unit, Fake-Host, Ladetests, funktionaler Filtertest) sind
       aktualisiert; alle Tests laufen.
  - Summary: Die Oberfläche lädt genau die Analyse, die der Nutzer gewählt hat. Das
    Backend prüft, dass sie zum Patienten gehört und SNV-Daten hat; die
    vorläufige automatische Wahl verschwindet. Zweiter Schritt von
    STORY-008.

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
