# Project Backlog Archive

Completed and rejected work items, moved unchanged from `TODO.md` after the
project owner's decision.

Format: Claude_Harness backlog format version 2. The rules are defined in
`docs/techdocs/interfaces.md` of the ToDo Viewer.

## Work items

- `TASK-004` **Atomaren benutzerisolierten Load-Cache implementieren**
  - Uid: 028d4877-8c5a-47c7-9275-98ee9e0e37cc.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: VariantFilter / Cache.
  - Priority: Important.
  - Dependencies: `TASK-002`.
  - Goal: Einen In-Memory-Cache mit genau einem aktuellen, vollständig einem
    Benutzer zugeordneten Load bereitstellen.
  - Completion criteria: Der Cache speichert Benutzer-ID, Load-ID oder
    Generation, Patientenliste, `raw_data`, die daraus erzeugte
    `variant_map` und Metadaten; `raw_data` ist autoritativ und die Map ein
    abgeleiteter Filterindex; ein neuer gemeinsamer Cache-Stand wird erst
    nach vollständig erfolgreichem Load und erfolgreicher Map-Erzeugung
    veröffentlicht; fehlgeschlagene Loads oder Transformationen lassen den
    bestehenden Cache unverändert; ältere Loads überschreiben keinen neueren
    Stand; User-Isolation wird an jeder Lese- und Schreibgrenze
    durchgesetzt; Rohdaten und Map werden nicht unabhängig voneinander
    aktualisiert; eine optionale Größenbegrenzung kann vor Veröffentlichung
    geprüft werden.
  - Summary: Der Cache hält pro Benutzer genau einen aktuellen,
    vollständigen Load-Stand und schützt ihn vor gleichzeitigen oder
    überholten Schreibvorgängen.
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `STORY-005` **REST-Funktionen allgemein durch Plugins deklarieren**
  - Uid: 3ef64d32-6d4f-47dd-bafe-6e73076edfe2.
  - Type: Story.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: Plugin-System / UserApi.
  - Priority: Prospective.
  - Dependencies: `TASK-011`.
  - Goal: Plugins sollen freigegebene REST-Funktionen deklarieren können,
    ohne für jede Funktion eine individuelle Änderung der statischen
    UserApi-Routen zu benötigen.
  - Completion criteria: Ein geeigneter Deklarations- oder Dispatchvertrag
    ist definiert; Plugins können Pfad, Methode, interne Funktion und
    Berechtigungsanforderung beschreiben; nur explizit freigegebene
    Funktionen werden veröffentlicht; Routen werden rechtzeitig vor
    Rocket-Ignition bereitgestellt; ein Beispielplugin sowie Routing- und
    Sicherheitstests verifizieren die Erweiterbarkeit.
  - Summary: `PluginManifest`/`PluginEndpointDescriptor` und
    `IPlugin::handle_endpoint()` (im `UseCases`-Crate) erlauben Plugins,
    ihre REST-Endpunkte selbst zu deklarieren; `UserApi` bleibt für Rocket,
    HTTP, CORS, Auth und OpenAPI zuständig.
  - Resolution: Implementierung im Code umgesetzt und konfiguriert;
    Architektur-Regeln in `.harness/project-rules.md` (Abschnitt
    `ARCH-API-*`) definiert.

- `TASK-009` **SNV-Filterengine implementieren**
  - Uid: 41dbd091-5a4a-4f5b-93ae-95d96cb18904.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-008`.
  - Goal: Die typisierten `FilterSettings`-Filter deterministisch und ohne
    Mutation des Caches auf SNV-Rohdaten anwenden.
  - Completion criteria: Simple Filter reduzieren nur Index-Varianten und
    vermeidbare Wiederholungsscans; VariantMatcher vergleicht SNVs über
    Chromosom, Position, Referenz- und Alternativallel; fehlende
    Elternvarianten werden als Wildtyp behandelt; LOH wird als HOM behandelt
    und `unk` ignoriert; Index-only-, Duo- und Trio-Prüfungen liefern die
    spezifizierten DOM-, REC- und COMP_HET-Ergebnisse; COMP_HET findet zwei
    verschiedene heterozygote Varianten im selben Gen und behält beide bei;
    die Gen-MOI-Prüfklasse liefert zunächst `not_known`, wobei Stringent
    diesen Status verwirft und der nicht-stringente Modus ihn durchlässt;
    `SnvCache` bleibt unverändert, während eine erfolgreiche Filterung den
    vorherigen Filterergebnis-Cache ersetzt; Unit-Tests decken
    Variantenvergleich, Zygositätsfälle, Familienfälle, COMP_HET-Paare,
    Stringent und nicht-stringentes `not_known`, Operatoren sowie Randfälle
    ab.
  - Summary: Die eigentliche Filter- und MOI-Auswertungslogik, die aus den
    Rohdaten und den `FilterSettings` das Filterergebnis berechnet.
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `TASK-011` **Minimalen Plugin-zu-REST-Integrationsweg bereitstellen**
  - Uid: 4c25391e-f7e5-4a8e-8ae0-e18ac2fb970d.
  - Type: Task.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: UserApi / Plugin-System.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Einen minimal-invasiven und für Lade- sowie Filterfunktionen
    wiederverwendbaren Weg zwischen der bestehenden REST-API und dem
    VariantFilter-Plugin auswählen und bereitstellen.
  - Completion criteria: Feste VariantFilter-Endpunkte, ein generischer
    Plugin-Dispatcher und eine Startzeit-Registrierung sind verglichen; die
    kleinste tragfähige Lösung ist begründet ausgewählt; Lade- und
    Filterfunktionen können an das konfigurierte Plugin delegiert werden;
    die verifizierte Benutzeridentität wird weitergereicht; interne
    Plugin-Funktionen werden nicht unbeabsichtigt öffentlich erreichbar; die
    Orchestrierung vermeidet einen verschachtelten synchronen Aufruf des
    MolgenDB-Plugins aus einem bereits durch den globalen Plugin-Manager
    gesperrten VariantFilter-Plugin.
  - Summary: Das Plugin meldet seine REST-Endpunkte über ein Manifest an und
    die UserApi delegiert Anfragen typisiert daran, statt eigene Routen pro
    Funktion zu pflegen.
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `TASK-001` **SNV-Ladeumfang und Analyseauswahl spezifizieren**
  - Uid: 4d16131c-a206-4e88-a7f6-9b5f4b878109.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: MolgenDB / VariantFilter.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Die genaue Datenbankauswahl und das Fehlerverhalten für einen
    patientenbezogenen SNV-Load festlegen.
  - Completion criteria: Eingabe, Analyseauswahl, Fehlerverhalten,
    Atomarität, Tabellenpfad, Caller-Grenze, Datenumfang, Identitäten,
    Vorkommensgrenze, Annotationsrepräsentation und Abfragegrenzen sind
    eindeutig spezifiziert; die Regeln widersprechen weder dem Live-Schema
    noch dem aktuellen Uploadpfad.
  - Summary: Die Spezifikation legt fest, welche Analyse pro Patient geladen
    wird und wie mit fehlenden Analysen umgegangen wird — inklusive des
    bewusst temporären `analyses[0]`-Workarounds, solange die UI keine
    Analyseauswahl kennt (siehe `TASK-007`).
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `TASK-002` **Dynamisches SNV-Rohdatenmodell definieren**
  - Uid: aac3aa12-3234-4ec4-aeb4-04ae6810f24e.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-001`.
  - Goal: Ein internes Rohdatenmodell definieren, das vollständige
    SNV-Daten, Patienten- und Analysezuordnung sowie unbekannte Annotationen
    verlustfrei abbildet.
  - Completion criteria: Feste Identitäts- und SNV-Felder sind definiert;
    Annotationen werden als dynamische JSON-kompatible Struktur mit
    unverändertem Datenbankwert, Annotation-ID und Unterstützung mehrerer
    Werte je Name abgebildet; das bekannte Typmapping ist explizit und
    versionierbar, während unbekannte Werte Strings bleiben;
    analyseabhängige Variantenvorkommen gehen nicht durch Deduplizierung
    verloren; alle im Ladeumfang verfügbaren Datenbank- und Herkunfts-IDs
    werden für eine spätere Rückabbildung mitgeführt; `raw_data` und die
    daraus erzeugte `variant_map` bilden denselben Load-Stand und werden nur
    gemeinsam atomar veröffentlicht; die Map kann `Variante → Patient →
    Liste von Vorkommens-IDs` abbilden und löst diese stabil gegen die
    autoritativen Rohdaten auf; das Modell ist serialisierbar, cachebar und
    filterbar; der Speichermehrbedarf gegenüber einem einzelnen Cache ist
    messbar; die spezifizierten kritischen Fälle bestehen und der neue
    Rust-Code erreicht grundsätzlich mindestens 85 Prozent Line Coverage;
    das angekündigte MOI-Annotationsfeld kann später als bekannte String-
    oder Enum-Annotation in das Typmapping aufgenommen werden.
  - Summary: `SnvRawData` und die daraus erzeugte `VariantMap` bilden das
    interne, verlustfreie Rohdatenmodell für SNVs inklusive dynamischer
    Annotationen.
  - Resolution: Vom Projektinhaber am 2026-07-28 nach erfolgreicher
    Implementierung und vollständiger Harness-Verifikation bestätigt.

- `TASK-013` **Lokale MolgenDB-Testfixtures direkt laden**
  - Uid: ad273bb6-bda3-429e-adc9-b129583f94e6.
  - Type: Task.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-07-28.
  - Area: MolgenDB / Testdaten.
  - Priority: Important.
  - Dependencies: `TASK-001`.
  - Goal: Die versionierten genetischen Testfixtures ohne
    MolgenDB-Upload-API oder API-Key reproduzierbar direkt in die lokale
    Entwicklungsdatenbank laden.
  - Completion criteria: Eine einzelne JSON-Datei oder alle JSON-Dateien
    eines Ordners können in deterministischer Reihenfolge geladen werden;
    der Import benötigt weder laufende MolgenDB-API noch API-Key; Patienten,
    Analysen, Sequenzen, Caller, SNVs, CNVs, Fusionen, Biomarker und
    dynamische Annotationen werden mit ihren Beziehungen angelegt;
    vorhandene natürliche Datensätze und Zuordnungen werden ohne Duplikate
    wiederverwendet; alle normalen Fixtures werden innerhalb einer
    Transaktion geladen und bei Fehler vollständig zurückgerollt; der
    optionale Edge-Case-SQL-Datensatz bleibt anwendbar; lokale Validierung
    kann ohne Datenbankzugriff ausgeführt werden; automatisierte isolierte
    Tests bestehen; ein Erstimport und ein identischer Wiederholungsimport
    gegen eine frisch aufgesetzte lokale Testdatenbank bestätigen die
    erwarteten Tabellen- und Beziehungszahlen.
  - Summary: `docs/TestCases/molgen/upload_test_fixtures.py` lädt die
    versionierten JSON-Testfixtures reproduzierbar direkt in die lokale
    Entwicklungsdatenbank, ohne MolgenDB-API oder API-Key.
  - Resolution: Vom Projektinhaber am 2026-07-28 nach erfolgreichem Erst-
    und Wiederholungsimport sowie vollständiger automatisierter Verifikation
    bestätigt.

- `TASK-003` **SNV-Rohdaten aus MolgenDB extrahieren**
  - Uid: b10b559b-0a52-4b20-bd3b-dd57eee9c70d.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: MolgenDB / VariantFilter.
  - Priority: Important.
  - Dependencies: `TASK-001`, `TASK-002`.
  - Goal: Die spezifizierten SNV-Rohdaten einschließlich dynamischer
    Annotationen für die ausgewählten Patienten aus MolgenDB extrahieren und
    in das interne Modell überführen.
  - Completion criteria: Datenbankabfragen sind ausschließlich lesend und
    parametrisiert; das bestehende MolgenDB-Schema bleibt unverändert und
    die Änderung enthält weder Migrationen noch DDL; Patienten- und
    Analysegrenzen werden eingehalten; alle spezifizierten Varianten-,
    Zuordnungs- und Annotationsdaten einschließlich ihrer IDs werden
    vollständig gemappt; die Implementierung verwendet die bestehenden
    Rust-Muster für Connector, Lesetransaktion, Fehlerabbildung und
    Plugin-Dispatch oder dokumentiert eine notwendige begrenzte Abweichung;
    Fehler behalten ihre technische Ursache und werden an der Plugin-Grenze
    angemessen übersetzt; repräsentative Integrationstests bestätigen
    Varianten-, Vorkommens-, Patienten-, ID- und Annotationszahlen.
  - Summary: Die eigentliche Datenbankabfrage gegen MolgenDB, die SNVs und
    Annotationen für die ausgewählten Patienten lädt.
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `TASK-008` **FilterSettings-Vertrag definieren**
  - Uid: eb9a325f-47ec-4458-b3bb-455680b5821b.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-07-27.
  - Area: VariantFilter / API-Vertrag.
  - Priority: Important.
  - Dependencies: `STORY-001`.
  - Goal: Den typisierten POST-Vertrag `FilterSettings` für registrierte
    Simple-, Complex- und Custom-Filter definieren.
  - Completion criteria: `FilterSettings`, Simple- und Complex-Parameter
    sowie `CustomFilter` sind eindeutig serialisierbar; Elternrollen sind
    für Index-only, Duo und Trio validiert; komplexe Modi und die Wirkung
    aller aktivierten Optionen sind beschrieben; Custom Filter definieren
    Spalte, Datentyp, Operator und dessen Werte; ungültige Felder, Typen,
    Operatoren und Familienkonstellationen erzeugen verständliche Fehler;
    der Vertrag begrenzt die erste Ausbaustufe auf SNVs und dokumentiert die
    vorbereitete Gen-MOI-Prüfung sowie Stringent korrekt.
  - Summary: Definiert das JSON-Schema, mit dem ein API-Nutzer Filter
    (Feldvergleiche, Vererbungsmodus, freie Spaltenfilter) beschreibt.
  - Resolution: Vom Projektinhaber am 2026-09-25 bestätigt.

- `TASK-014` **Architekturregeln ins Claude-Harness-Format übertragen**
  - Uid: 9105ef05-b24a-4421-b6cb-6890ac989acf.
  - Type: Task.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-11-12.
  - Area: VariantFilter / Architektur / Doku.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Die Architekturregeln aus docs/oldVersions/project-rules.md
    einzeln mit dem Projektinhaber auf Aktualität prüfen und die gültigen in
    docs/development/architecture.md (bei Bedarf Scope-Dateien) für den
    heutigen Stand übernehmen.
  - Completion criteria: Jede Regel (ARCH-GOV, ARCH-PLUG, ARCH-API,
    ARCH-CONC, ARCH-ERR, ARCH-SEC) ist als übernommen, angepasst oder
    verworfen entschieden und in den Notizen dokumentiert; übernommene
    Regeln verweisen auf heutige Pfade (Plugin-SDK statt UseCases) und
    nennen, wo möglich, einen mechanischen Test; die Schichtregel Api →
    Application → Domain/Entities samt Adapters ist festgelegt;
    docs/techdocs/architecture.md und interfaces.md beschreiben den
    aktuellen Stand; die Änderung ist vom Projektinhaber freigegeben.
  - Summary: Architekturregeln aus docs/oldVersions/project-rules.md einzeln
    prüfen und ins Harness-Format übernehmen.
  - Resolution: Vom Projektinhaber am 2026-11-12 bestätigt.

- `TASK-015` **Fachmodell in einem einzigen Domain/ bündeln**
  - Uid: 7a727168-b2bb-4b73-ba2c-3d3e3bbee0d3.
  - Type: Task.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-11-12.
  - Area: VariantFilter / Architektur.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Datentypen und die Regeln, die sie erzeugen, prüfen und umwandeln,
    liegen in einem einzigen Ordner src/Domain/ wie im Cookbook des
    EZF-Backend; src/Entities/ existiert nicht mehr.
  - Completion criteria: src/Entities/ existiert nicht mehr; alle Importe
    zeigen auf Domain; cargo test und der Architekturtest laufen grün;
    architecture.md, Techdocs und README nennen Domain statt Entities (mit
    Freigabe des Projektinhabers); der öffentliche Pfad
    VariantFilter::Entities ist durch VariantFilter::Domain ersetzt, ein
    Übergangs-Reexport ist nicht nötig, Abnehmer bzw. Doku sind geprüft.
  - Summary: Daten und Fachregeln in einem Ordner Domain/ bündeln, wie im
    Cookbook des Backends beschrieben.
  - Resolution: Vom Projektinhaber am 2026-11-13 bestätigt.

- `TASK-017` **Gemeinsames Fehler-Enum einführen und Cache-/Owner-Fehler umstellen**
  - Uid: d9dcaeac-f067-4b2e-be2f-4bd5776f501f.
  - Type: Task.
  - Parent: `STORY-006`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-13.
  - Area: VariantFilter / Api / Fehlerbehandlung.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Das gemeinsame Fehler-Enum in Domain und die eine Übersetzung in
    Api (Schlüssel → Status, Code, Text) bestehen; die Cache- und
    Owner-Fehler beider Caches laufen darüber, sodass ein fremder
    Cache-Eintrag an allen Endpunkten mit 403 statt 500 gemeldet wird.
  - Completion criteria: 1. Das gemeinsame Fehler-Enum liegt an einem Ort in Domain; jeder
       Eintrag hat einen Kommentar, wann er gilt.
    2. Api hat genau eine Übersetzung für das Enum, ohne Pauschalzweig.
    3. Die Fehler aus SnvCacheError, SnvCacheAccessError und
       FilteredCacheError sowie der Owner-Vergleich in filter_snv_data und
       SnvLoadError::OwnerMismatch laufen über das gemeinsame Enum.
    4. /loadSnvData, /getSnvCache und /filterSnvData (Lesen des Caches und
       Veröffentlichen des Filterergebnisses) antworten bei fremdem
       Cache-Eintrag mit 403 variant_filter_owner_mismatch.
    5. Tests zuerst: je Endpunkt ein Test für den 403-Fall.
    6. Alle übrigen Status und Codes bleiben unverändert.
    7. Die Beschreibung des Fehlerkonzepts besteht und ist in
       docs/development/architecture.md als Pflichtlektüre für
       PluginEndpointError eingetragen (Required on use).
    8. docs/techdocs/interfaces.md nennt die geänderten Status.
    9. cargo test läuft grün.
  - Summary: Erster Schritt der einheitlichen Fehlermeldungen: Die eine
    Fehlerliste und die eine Übersetzung in der API entstehen, und die
    Cache-Fehler nutzen sie. Dadurch wird ein fremder Cache-Eintrag überall
    mit 403 statt 500 beantwortet.
  - Resolution: Vom Projektinhaber am 2026-11-16 bestätigt.

- `TASK-018` **Ladefehler auf das gemeinsame Fehler-Enum umstellen**
  - Uid: 68257561-816a-4537-9483-8efbde882a52.
  - Type: Task.
  - Parent: `STORY-006`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-13.
  - Area: VariantFilter / Api / Fehlerbehandlung.
  - Priority: Normal.
  - Dependencies: `TASK-017`.
  - Goal: Alle Fehler des SNV-Ladens (SnvLoadError, SnvSourceError,
    SnvLoadReadError, SnvModelError) laufen über das gemeinsame Fehler-Enum
    und die eine Übersetzung in Api.
  - Completion criteria: 1. SnvLoadError, SnvSourceError und SnvLoadReadError sind durch Einträge
       des gemeinsamen Enums ersetzt.
    2. Ein Datenmodellfehler (SnvModelError) wird als Eintrag LoadFailed mit
       der Meldung im Detail gemeldet; es gibt keinen eigenen Eintrag.
    3. load_error in Api ist entfernt; /loadSnvData nutzt die eine
       Übersetzung.
    4. Status und Codes von /loadSnvData sind unverändert, außer: ein
       Cache-Ausfall beim Laden meldet variant_filter_cache_failed statt
       variant_filter_load_failed (Entscheidung D1, 2026-11-16); die
       bestehenden Lade-Tests bleiben im Inhalt unverändert grün.
    5. Jeder neue Eintrag ist im Umsetzungsplan mit Begründung genannt
       (R-ERR-4).
    6. cargo test läuft grün.
  - Summary: Zweiter Schritt: Die Fehler beim Laden der SNV-Daten nutzen die
    gemeinsame Fehlerliste. Für Clients ändert sich nichts.
  - Resolution: Vom Projektinhaber am 2026-11-16 bestätigt.

- `TASK-019` **Filterfehler umstellen und Fehlerkonzept absichern**
  - Uid: fd55516f-6407-4802-bf27-da595e65ff76.
  - Type: Task.
  - Parent: `STORY-006`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-13.
  - Area: VariantFilter / Api / Fehlerbehandlung.
  - Priority: Normal.
  - Dependencies: `TASK-018`.
  - Goal: Die Fehler des Filterns (FilterEngineError, FilterSettingsError)
    laufen über das gemeinsame Fehler-Enum; die alten Übersetzer sind
    entfernt und ein Architekturtest sichert das Konzept ab.
  - Completion criteria: 1. FilterEngineError ist durch Einträge des gemeinsamen Enums ersetzt.
    2. FilterSettingsError reist als Detailangabe eines Eintrags
       „Filtereinstellungen ungültig“ mit (Variante A) und liegt am Ort des
       gemeinsamen Enums.
    3. In Api gibt es keine Übersetzer je Bereich mehr und keine direkt im
       Handler gebaute Fehlerantwort für Fehler aus Application.
    4. Ein Architekturtest in
       tests/implementation/unit/architecture_rules.rs schlägt fehl, wenn
       ein Fehler-Enum außerhalb des einen Orts entsteht oder die
       Übersetzung einen Pauschalzweig hat.
    5. Die Übergangsklausel in R-ERR-1 ist entfernt (Freigabe des
       Projektinhabers).
    6. docs/techdocs/interfaces.md und docs/techdocs/architecture.md
       beschreiben den Stand.
    7. Status und Codes von /filterSnvData sind unverändert.
    8. cargo test läuft grün.
  - Summary: Letzter Schritt: Auch die Filterfehler nutzen die gemeinsame
    Fehlerliste, die alten Übersetzungen entfallen, und ein Test verhindert,
    dass wieder eigene Fehlerlisten entstehen.
  - Resolution: Vom Projektinhaber am 2026-11-16 bestätigt.

- `STORY-006` **Fehler einheitlich melden: ein Schlüssel-Enum, eine Übersetzung**
  - Uid: b89d231e-dd80-4777-a1c4-01ac4631e95d.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-13.
  - Area: VariantFilter / Api / Fehlerbehandlung.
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
  - Resolution: Vom Projektinhaber am 2026-11-16 bestätigt.
