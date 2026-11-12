# TASK-014 — Architekturregeln ins Claude-Harness-Format übertragen

## State

- Goal/Status: Abgeschlossen und vom Projektinhaber bestätigt; auf main gemergt, Release 0.9.95.
- Next step: Keiner in diesem Task; weiter mit TASK-015 und nach der Klärung am 2026-11-24 mit TASK-016.
- Open:
  - snv_cache_owner_mismatch in filter_snv_data auf 403 umstellen? (2026-11-12)
  - Klärung Cancellation-Token und Diagnosedetails bis 2026-11-24 (Memo) (2026-11-12)
- Decided:
  - Regeln folgen der Plugin-Struktur des Backends; architecture.md verweist auf die Kopie in docs/EZF-Backend_core_rules/ und enthält eigene prüfbare Regeln (2026-11-12)
  - Strikte Außengrenze: Backend, Plugin-Platform, Plugin-SDK nie ändern, nichts nachbauen, Bedarf dem Projektinhaber vorlegen (2026-11-12)
  - Schichttabelle Entities <- Application <- Adapters/Api, Support nur aus Adapters; Domain/ Übergang bis TASK-015 (2026-11-12)
  - R-API-1..4, R-CONC-1..4, R-ERR-1..3, R-SEC-1..3 übernommen; ARCH-GOV und ARCH-SEC-003..006 gestrichen (2026-11-12)
  - R-CONC-5 vorläufig bis 2026-11-24, danach hält die KI ohne Klärung vor Änderungen an Api/Load/Filter an; abgebrochener Load behält den vorherigen Stand (2026-11-12)
  - Fehlerdetails und Logs: nur DB-UUIDs, wenn sie die Fehlerbehebung erleichtern (2026-11-12)
  - Architekturtest tests/implementation/unit/architecture_rules.rs; Port SnvLoadSource mit SnvSourceError; Status je Fehlerart in load_snv_data (2026-11-12)
- References: docs/development/architecture.md; docs/EZF-Backend_core_rules/; docs/oldVersions/project-rules.md; TASK-015, TASK-016; Memo new-klaerung-plugin-core.md

State confirmed after entry 2026-11-12 — Abschluss (47e539de4650)

## 2026-11-12 — Vorbefund Code gegen alte Regeln

### Discussed

- Stand 2026-11-11: Arbeitsbaum sauber, Letzter Commit d54d4d2, cargo check --tests fehlerfrei; Plugin hängt am Plugin-SDK (PluginContracts, Rev f7ba132b). docs/development/architecture.md und docs/techdocs/*.md sind noch leere Templates; die Regeln stehen nur in docs/oldVersions/project-rules.md (Monorepo-Zeit).
- Ist-Struktur: Domain, Entities, Application (inkl. filter_engine), Adapters/Reading, Api, Support. Domain/Entities importieren weder Application, Api, Adapters noch PluginContracts; Application importiert weder Api, Adapters noch PluginContracts; nur Adapters/Reading/Molgen.rs nutzt PluginContracts (DB) und implementiert Application::load::SnvLoadSource.
- ARCH-PLUG-001 (buildProtocol-Fallback) und ARCH-PLUG-005 (Vier-Modul-Layout mit Operations/Functions, IDomain, UseCases) sind veraltet; Ersatz: PluginEndpointError::not_supported in Api::handle und Schichten Api -> Application -> Domain/Entities plus Adapters. ARCH-PLUG-002/003 betreffen den alten function_modules-Mechanismus, vermutlich hinfällig; ARCH-PLUG-004 neu zu fassen (Kern liegt im SDK-Repo).
- ARCH-API-001..003, 005..007 inhaltlich weiter erfüllt (Manifest-Endpunkte, kein Rocket, opake session_id), Verweise zeigen jetzt ins SDK. ARCH-API-004 (Contract-Version) und ARCH-API-008 (globale Mutex) gehören zu SDK/Host.
- ARCH-CONC-002 Ticket-Muster erfüllt (begin_load/publish/abort_load in Application/cache.rs). ARCH-CONC-001 (Lock über I/O) und ARCH-CONC-003 (Begründungskommentar der zwei OnceLock-Singletons SNV_CACHE, FILTERED_RESULT_CACHE) nicht geprüft.
- ARCH-ERR-001/002: alte Mechanik (ERRORREPO, NetworkResponse) entfällt, heute PluginEndpointError mit Statuscode. ARCH-ERR-003: src/Api/mod.rs:67-68 nutzt unwrap() für Beispiel-UUIDs im Produktivcode; Inline-Tests siehe TASK-012. ARCH-SEC: allgemein gültig, Auth-Regeln betreffen UserApi; SQL-Allowlist (SEC-003) nicht geprüft.
- ARCH-GOV-001 ist im neuen Template als Changing-these-rules enthalten, ARCH-GOV-002 beschreibt das Monorepo und ist neu zu fassen.

### Decided

- Noch nichts. Regeln werden einzeln mit dem Projektinhaber geprüft (übernehmen/anpassen/verwerfen); Änderung an architecture.md wird erst nach Freigabe verbindlich.

### Open

- Wohin gehören Host- und SDK-Regeln (ARCH-API-004, ARCH-API-008, ARCH-PLUG-004): Inherited rules oder SDK-Regeln?
- Soll die Schichtregel mit einem mechanischen Architekturtest (Importrichtung) abgesichert werden?
- Prüfen: Lock-Haltedauer in den Caches, Singleton-Begründung, SQL-Allowlist.
- unwrap() in Api/mod.rs:67-68 beheben oder dulden?

## 2026-11-12 — Nachprüfung und Themenplan

### Discussed

- Nachprüfung am Code (Stand 05cdf08, SDK-Rev e7053b0): Es gibt keine globalen OnceLock-Singletons mehr; SNV- und Ergebnis-Cache gehören der Plugin-Instanz (src/lib.rs). ARCH-CONC-003 ist damit erfüllt; die Regel bleibt als Verbot neuer Singletons sinnvoll.
- Locks in Application/cache.rs und filtered_cache.rs werden nur kurz für Map-Zugriffe gehalten; das Laden aus der DB läuft zwischen begin_load und publish ohne Lock (Ticket-Muster). ARCH-CONC-001 erfüllt.
- SQL kommt ausschließlich aus eingebetteten Assets (sql/snv_loaded.sql via rust-embed); kein dynamischer SQL-Aufbau. ARCH-SEC-003 erfüllt.
- unwrap() in src/Api/mod.rs:66-67 parst konstante UUID-Literale für das Swagger-Beispiel; ersetzbar durch Uuid::from_u128 ohne unwrap. Die übrigen expect()/unwrap() liegen in #[cfg(test)].
- Themenplan: (1) Schichten und Abhängigkeitsrichtung inkl. Architekturtest, (2) Plugin-Vertrag/REST (ARCH-PLUG, ARCH-API), (3) Nebenläufigkeit (ARCH-CONC), (4) Fehlerbehandlung (ARCH-ERR), (5) Sicherheit (ARCH-SEC), (6) Governance (ARCH-GOV) und Ort für SDK-/Host-Regeln.

### Decided

- Noch nichts.

### Open

- Thema 1: Schichtregel und Architekturtest.

## 2026-11-12 — Abgleich mit der Plugin-Struktur des EZF-Backend

### Discussed

- Einwand des Projektinhabers: Das Backend hat sich geändert; die Regeln müssen der dortigen Plugin-Struktur folgen und detaillierter erarbeitet werden. Die Frage zu Thema 1 (Schichtregel, Architekturtest) wurde deshalb nicht beantwortet.
- Quelle: ukf-hoppmann/EZF-Backend, Branch DynamicRestAPI (9750cde, 2026-11-10); main/Development stehen noch auf 2026-10-01 ohne Plugin-SDK. Maßgebliche Doku: docs/DOMAIN_PLUGIN_COOKBOOK.md, docs/REST_API_ARCHITECTURE.md, docs/DATABASE_PLUGIN_ARCHITECTURE.md (Stand 2026-11-09). Das Backend hat keine eigene Architekturregeldatei; Plugin-Platform und Plugin-SDK sind Submodule (ukf-kohnke/EZF-Plugin-Platform).
- Vorgegebene Plugin-Form laut Cookbook: lib.rs (IPlugin, declare_plugin!), Api/ (Manifest und Dispatch), Application/ (Use Cases), Domain/ (Fachtypen und -regeln), Adapters/ (DB und externe Systeme), Support/ (Mapping/Hilfen). Abhängigkeitsrichtung von Endpunkt-/Adaptercode zu Application und Domain, nie von Fachlogik zu Rocket, ApplicationConfig oder einem DB-Treiber.
- Schwester-Plugins ProcessTracker und PatientMaster haben dieselbe Form (Api, Application, Entities, Adapters/Reading|Writing, Support; ohne Domain) und denselben Importgraph: Api -> Application, Entities, Adapters, PluginContracts; Application -> Entities; Adapters -> Application, Entities, Support, DatabaseContracts/PluginContracts; Support ohne interne Importe. VariantFilter passt dazu und hat zusätzlich Domain.
- Weitere Vorgaben aus der Backend-Doku, die alte Regeln ersetzen oder neu sind: Endpunkte nur über PluginManifest (statt ARCH-API-001); kein Rocket, kein Cookie/Token im Plugin (ARCH-API-002/007); Fehler als PluginEndpointError mit 4xx/5xx, nie 200 mit null oder Fehlerobjekt, 204 ohne Body (ersetzt ARCH-ERR-002); Nutzer- und Diagnosemeldung getrennt; DB nur über host-gelieferte PluginDatabaseCapability und with_database_executor, keine Abhängigkeit zu MolgenDB/Treibern, fehlende Capability ist ein expliziter Fehler; gebundene Parameter statt verketteter Eingaben (verwandt mit ARCH-SEC-003); Session-Caches mit session_id als Schlüssel und Bereinigung in on_session_closed, nie nur nach Username; lange Operationen prüfen das Cancellation-Token an sicheren Stellen (neu); keine zweite Kopie von PluginContracts/ABI-Typen, SDK-Pin gemeinsam mit dem Backend-Submodul pflegen (neu).
- Hinfällig durch den Host: ARCH-API-008 (globaler Mutex entfällt, Host steuert Zulassung und Warteschlange), ARCH-PLUG-002/003 (function_modules), ARCH-PLUG-001 (buildProtocol). ARCH-API-004 liegt im SDK; Contract-Versionen 9 (logisch) und ABI V2 sind unabhängig.
- Auffälligkeiten: Die Backend-Doku nennt den VariantFilter-SDK-Pin f7ba132b, VariantFilter pinnt inzwischen e7053b0. Das Cookbook nennt PLUGIN_CONTRACT_VERSION einmal 9 und einmal 8. VariantFilter prüft Cancellation nur beim Eintritt in handle_endpoint, nicht in Laden oder Filtern.

### Decided

- Noch nichts. Arbeitsweise neu: Regeln werden aus der Plugin-Struktur des Backends (DynamicRestAPI) abgeleitet und einzeln entschieden.

### Open

- Grundsatz: Ist die Backend-Doku (Cookbook) die verbindliche Quelle, auf die architecture.md verweist?
- Rolle von Domain neben Entities in VariantFilter.
- Cancellation-Prüfungen in Laden/Filtern.
- Abweichender SDK-Pin gegenüber der Backend-Doku.

## 2026-11-12 — Grundsatz Quelle und Rolle von Domain

### Discussed

- Quelle der Regeln. Optionen: (a) Verweis auf das Backend-Cookbook plus eigene kurze, prüfbare Regeln; (b) alles vollständig in architecture.md übernehmen (unabhängig, aber doppelte Pflege und Drift); (c) nur Verweis (keine prüfbaren Regeln, keine Tests). Empfehlung: (a).
- Domain neben Entities. Optionen: (a) beide behalten (Domain intern, Entities Wire-Contract), passt zum heutigen Code; (b) an die Schwester-Plugins angleichen, nur Entities (Codeänderung, Folge-Task); (c) zuerst im Backend klären. Empfehlung war (a).

### Decided

- Open from 2026-11-12 (Quelle) resolved: architecture.md verweist auf das DOMAIN_PLUGIN_COOKBOOK des Backends als verbindliche Plugin-Vorgabe und formuliert die für VariantFilter prüfbaren Punkte als eigene MUST/SHOULD-Regeln, mit Tests wo möglich.
- Open from 2026-11-12 (Domain) resolved: VariantFilter wird an die Schwester-Plugins angeglichen; Zielbild ist nur Entities/. Grund: einheitliche Plugin-Struktur im Backend. Option (a) beide behalten verworfen.

### Open

- Wie die Regel den Übergang beschreibt, solange Domain/ noch existiert, und ob ein Folge-Task für die Zusammenführung angelegt wird.

## 2026-11-12 — Thema 1: Plugin-Form und Schichten

### Discussed

- Vorschlag Schichttabelle nach dem Vorbild ProcessTracker/PatientMaster: Entities importiert nur std/serde/chrono/uuid; Application nur Entities (I/O über Port-Traits in Application); Adapters darf Application (Ports), Entities, Support, PluginContracts/DatabaseContracts, nicht Api; Api darf Application, Entities, Adapters, PluginContracts; Support nichts Internes; lib.rs darf Api, Cache-Typen aus Application und das SDK. Alternativen: Support auch für Api/Application öffnen (verworfen, weicht von den Schwester-Plugins ab).
- Übergang für Domain/: (a) befristete Ausnahme mit denselben Einschränkungen wie Entities plus Folge-Task; (b) Zusammenführung vorziehen; (c) Ausnahme ohne Task. Empfehlung (a).
- Architekturtest: Rust-Integrationstest, der die Quellen unter src/ liest und verbotene Importe meldet, oder nur Regeltext. Empfehlung Test.

### Decided

- Schichttabelle wie vorgeschlagen übernommen.
- Open from 2026-11-12 (Übergang Domain/) resolved: Domain/ ist in der Regel eine befristete Ausnahme mit den Einschränkungen von Entities; Folge-Task TASK-015 „Domain/ in Entities/ überführen“ angelegt.
- Architekturtest wird ein Rust-Test (Arbeitstitel tests/architecture_layers.rs), umgesetzt nach Freigabe der Regeln.

### Open

- Thema 2: Plugin-Vertrag und REST (Manifest, Fehler-Semantik, Principal/Session, DB-Capability).

## 2026-11-12 — Thema 2: Rückfragen zu REST-Regeln, SDK-Pin und Außengrenze

### Discussed

- Der Projektinhaber bat vor der Entscheidung um eine Liste je Regelkandidat (Zweck, Einordnung in den neuen Core, Umsetzung in den Schwester-Plugins), um eine Erklärung des SDK-Pins und um eine präzisere Fassung von ARCH-PLUG-004/ARCH-API-004.
- Befund Schwester-Plugins (EZF-Backend@DynamicRestAPI): Manifest mit get()/post() und PluginQueryParameterDescriptor in Api/mod.rs; Fehler über PluginEndpointError::bad_request/not_found/internal/not_supported, Erfolg über json(200) bzw. no_content(); Principal nur user_id/username; DB-Capability in on_load_with_host, Aufruf über with_database_executor in lib.rs, Queries über execute_database_query in Adapters; SQL als rust-embed-Assets unter sql/ mit gebundenen Parametern; Cancellation nur am Eintritt geprüft; unwrap()/expect() kommen auch in Produktivcode der Schwestern vor. VariantFilter nutzt dieselben Muster.
- SDK-Pin: Das Backend-Submodul Plugins/VariantFilter steht auf 2845c6d, das bereits e7053b0 pinnt; die Backend-Doku (f7ba132b) ist veraltet. Im Backend-Build ersetzt [patch."https://github.com/ukf-kohnke/EZF-Plugin-SDK.git"] den Pin durch das lokale Plugin-Platform/Plugin-SDK; der Pin wirkt nur beim eigenständigen Build von VariantFilter (cargo test, cargo build hier im Repo).

### Decided

- Noch nichts zu Thema 2.

### Open

- Entscheidung R-API-1..4, SDK-Pin-Regel und Außengrenze nach der Erläuterung.

## 2026-11-12 — Thema 2: Entscheidung Plugin-Vertrag, SDK-Pin und Außengrenze

### Discussed

- Nach der Erläuterung (Eintrag davor) entschied der Projektinhaber über R-API-1..4, die Pin-Regel und die Außengrenze.
- Außengrenze: Vorschlag war, Änderungen an SDK, Plugin-Platform und Backend zu benennen und nachzufragen. Der Projektinhaber verlangt eine deutlich strengere Fassung. Grund: Das Backend entsteht größtenteils ohne KI; Arbeit an VariantFilter darf dort nicht hineingrätschen.

### Decided

- R-API-1 (Endpunkte nur per Manifest), R-API-2 (Host-Grenze, session_id nur Cache-Schlüssel), R-API-3 (Fehler-Semantik), R-API-4 (DB über Host-Capability, gebundene Parameter, SQL aus Assets) werden wie vorgeschlagen übernommen.
- SDK-Pin: PluginContracts nur als unveränderlicher Git-Pin, der dem SDK-Stand im Backend-Submodul entspricht; Hochziehen nur gemeinsam mit dem Backend. ARCH-API-004 (Versionierung) wird nicht übernommen, sie gehört ins SDK.
- Außengrenze (ersetzt ARCH-PLUG-004), strikt: Die KI ändert die Repos EZF-Backend, Plugin-Platform und Plugin-SDK niemals, auch nicht auf Nachfrage aus dieser Arbeit heraus (Lesen ist erlaubt). Nachbauen, Kopieren oder Umgehen von SDK-, Host- oder Backend-Funktionalität im Plugin ist verboten. Braucht eine Änderung etwas von dort, stoppt die KI und legt den Bedarf dem Projektinhaber zur Klärung vor.
- Die Abweichung in der Backend-Doku (SDK-Pin f7ba132b) wird nur gemeldet, nicht korrigiert.

### Open

- Thema 3: Nebenläufigkeit und Cancellation.

## 2026-11-12 — Thema 3: Zustand und Nebenläufigkeit

### Discussed

- Hintergrund Backend: Host steuert Zulassung/Timeouts (16 Worker, 32 Calls, 30 s); in-process können mehrere Requests dieselbe Plugin-Instanz gleichzeitig aufrufen; Cancellation ist kooperativ. Schwester-Plugins sind zustandslos, die Regeln betreffen nur VariantFilter.
- Kandidaten: R-CONC-1 Locks kurz (aus ARCH-CONC-001, erfüllt); R-CONC-2 Ticket-Muster, bisher SHOULD, Vorschlag MUST (erfüllt); R-CONC-3 kein static/OnceLock/thread_local, Zustand gehört der Instanz (verschärftes ARCH-CONC-003, erfüllt); R-CONC-4 Session-Zustand über CachePolicy begrenzt und in on_session_closed/on_unload geleert (erfüllt); R-CONC-5 Cancellation an sicheren Stellen (neu, nicht erfüllt: nur Prüfung am Eintritt, Api::handle erhält das Token nicht).
- Optionen R-CONC-5: SHOULD plus Folge-Task (Empfehlung), MUST plus Folge-Task, nicht aufnehmen.

### Decided

- R-CONC-1 bis R-CONC-4 übernommen, R-CONC-2 als MUST.
- R-CONC-5 als MUST übernommen; der Ist-Stand ist bis zur Umsetzung ein bekannter Verstoß. Folge-Task TASK-016 „Cancellation in Laden und Filtern prüfen“ angelegt. Option SHOULD verworfen (Wunsch des Projektinhabers nach Verbindlichkeit).

### Open

- R-CONC-5 genauer klären (Wunsch des Projektinhabers): Prüfstellen, Verhalten bei Abbruch, Durchreichen ohne SDK-Import in Application.

## 2026-11-12 — R-CONC-5: Rückfrage zum Cancellation-Token

### Discussed

- Vorgelegt: fester Regelteil (nach Abbruch nie veröffentlichen, abort_load, 499 plugin_cancelled, eigener Port CancellationCheck in Application statt SDK-Import) und zwei Fragen (Prüfstellen: Phasengrenzen plus Schleifen oder nur Phasengrenzen; abgebrochener Load: vorherigen Stand behalten oder Session-Cache leeren).
- Der Projektinhaber kannte das Cancellation-Token noch nicht und bat zuerst um Erklärung. Erklärt: PluginCancellation ist kein Sicherheits-Token, sondern ein vom Host gesetzter Abbruch-Merker, den das Plugin selbst abfragt (is_cancelled). Laut Cookbook setzt der Host ihn bei Überschreiten des Call-Timeouts (30 s) und bei Lifecycle-Callback-Timeouts (10 s); Abbruch bei getrennter Client-Verbindung ist nicht dokumentiert. VariantFilter und die Schwester-Plugins prüfen ihn nur am Eintritt.

### Decided

- Noch nichts zu den Details von R-CONC-5.

### Open

- Prüfstellen und Verhalten des Session-Caches bei abgebrochenem Load.

## 2026-11-12 — R-CONC-5: Verwendung in den Schwester-Plugins und Vorgehen

### Discussed

- Antwort auf die Rückfrage: Der Token dient dazu, einen laufenden Aufruf abzubrechen; ProcessTracker (src/lib.rs:77) und PatientMaster (src/lib.rs:89) prüfen ihn nur am Anfang von handle_endpoint und ignorieren ihn in on_unload. Eine einmal gestartete Aufgabe läuft bis zum Ende; die Eintrittsprüfung greift nur, wenn der Abbruch schon vorher gesetzt war.
- Der Projektinhaber will regelmäßig prüfen, wie es das Cookbook vorsieht, aber nur, wenn das mit minimalem Aufwand wieder rückbaubar ist; die Absicht des Backends klärt er selbst. Memo new-klaerung-plugin-core.md mit Review 2026-11-24 angelegt (Alarme gibt es nur im ToDo-Viewer).
- Rückbaubarkeit: (a) nur Phasengrenzen (Load: vor DB, nach DB, vor publish; Filter: vor Lauf, vor Speichern) über einen Port CancellationCheck in Application, ein zusätzlicher Parameter durch Api -> load/filter, etwa sechs Prüfstellen: schnell ein- und ausbaubar. (b) zusätzlich Prüfungen in den Schleifen der Filterengine: greift in deren Innenleben, deutlich schwerer rückbaubar. (c) bis zur Klärung nur die Eintrittsprüfung behalten und danach nachziehen: kein Aufwand, aber R-CONC-5 ist bis dahin bewusst nicht erfüllt. Empfehlung: (c), TASK-016 erst nach der Klärung am 24.11. umsetzen; falls doch vorher, dann nur (a).

### Decided

- Cancellation soll regelmäßig geprüft werden, wie im Cookbook vorgesehen, sofern leicht rückbaubar; die Absicht klärt der Projektinhaber ab 2026-11-24 (Memo).

### Open

- Jetzt (a) umsetzen oder bis zur Klärung (c) abwarten; Status von R-CONC-5 im Regeltext bis dahin.

## 2026-11-12 — R-CONC-5: Vorgehen bis zur Klärung und Fristmechanik

### Discussed

- Variante (c) gewählt. Wunsch des Projektinhabers: R-CONC-5 trotzdem übernehmen, mit Hinweis, dass sie bis 2026-11-24 nicht streng gilt, und mit einem Mechanismus, der danach Fehler meldet, falls die Klärung ausbleibt.
- Prüfung der Fristmechanik: Ein Test, der ab einem Datum fehlschlägt, würde auch im EZF-Backend fehlschlagen, denn Plugins/VariantFilter ist dort Mitglied des Cargo-Workspaces (cargo test --workspace). Das verletzt die strikte Außengrenze. Alternativen: (1) Frist im Regeltext, durchgesetzt von der KI: Nach Ablauf blockiert sie Änderungen an Load/Filter/Api und meldet die überfällige Klärung; dazu die Memo-Wiedervorlage. (2) Test mit Datumsprüfung, aber nur bei gesetzter Umgebungsvariable, damit das Backend nicht betroffen ist; schlägt dann aber nicht automatisch fehl. Empfehlung: (1).

### Decided

- Variante (c): Bis zur Klärung bleibt es bei der Eintrittsprüfung wie in den Schwester-Plugins; TASK-016 wird erst danach umgesetzt.
- R-CONC-5 wird übernommen, mit Frist bis 2026-11-24.

### Open

- Fristmechanik (1) oder (2).

## 2026-11-12 — R-CONC-5: Fristmechanik und Abbruchverhalten entschieden

### Discussed

- Offene Punkte aus dem Eintrag davor: Fristmechanik (1) KI-Regel oder (2) Test mit Umgebungsvariable; Cache-Verhalten bei abgebrochenem Load (vorherigen Stand behalten oder leeren).

### Decided

- Open from 2026-11-12 (Fristmechanik) resolved: Weg (1). R-CONC-5 ist bis 2026-11-24 vorläufig; danach gilt sie voll. Ist die Klärung bis dahin nicht festgehalten, MUST die KI vor jeder Änderung an Api, Application/load* oder filter_engine anhalten und den Projektinhaber um Klärung bitten. Ein datumsabhängiger cargo-Test ist verworfen, weil er im Backend-Workspace mitläuft.
- Open from 2026-11-12 (Abbruchverhalten) resolved: Ein abgebrochener Load verwirft nur den neuen Ladevorgang; der zuletzt veröffentlichte Datensatz der Session bleibt nutzbar. Leeren verworfen (Datenverlust für den Nutzer). Gilt als Vorgabe für TASK-016.

### Open

- Thema 4: Fehlerbehandlung.

## 2026-11-12 — Thema 4: Fehlerbehandlung

### Discussed

- ARCH-ERR-001 (anyhow vs. ERRORREPO) und ARCH-ERR-002 (NetworkResponse) entfallen; die Außensemantik ist mit R-API-3 entschieden.
- Kandidaten: R-ERR-1 eigene Fehler-Enums je Use Case in Application, Übersetzung in Status/Code/Meldung nur in Api (wie ProcessTracker; in VariantFilter erfüllt bis auf den String-Fehler des Ports SnvLoadSource::load). R-ERR-2 Status je Fehlerart, 4xx für Client-Fehler, 5xx nur intern, kein pauschales 500 (heute nicht erfüllt: load_snv_data bildet alle SnvLoadError auf 500 ab, inkl. OwnerMismatch). R-ERR-3 kein unwrap/panic!/todo!/unimplemented! im Produktivcode (aus ARCH-ERR-003); Optionen MUST mit expect für geprüfte Invarianten (wie Schwester-Plugins), MUST ohne Ausnahme, SHOULD.

### Decided

- R-ERR-1 und R-ERR-2 übernommen.
- R-ERR-3 als MUST; expect("…") nur für direkt vorher geprüfte Invarianten mit begründender Meldung; Prüfung im Architekturtest.
- Die unwrap() in src/Api/mod.rs:66-67 (Ersatz durch Uuid::from_u128) und die pauschale 500 in load_snv_data werden im selben Umsetzungsschritt wie der Architekturtest behoben.

### Open

- Thema 5: Sicherheit.
- Ob der String-Fehler des Ports SnvLoadSource im selben Schritt ein Enum wird.

## 2026-11-12 — Thema 5: Sicherheit

### Discussed

- Zuordnung: ARCH-SEC-001 (keine Secrets) übernehmen; ARCH-SEC-002 in R-SEC-2 erweitern; ARCH-SEC-003 durch R-API-4 abgedeckt; ARCH-SEC-004 (Dateipfade) entfällt, VariantFilter hat keinen Dateizugriff, ein neuer wäre ohnehin eine Architekturänderung; ARCH-SEC-005/006 gehören zu UserApi (R-API-2).
- Neu: R-SEC-2 keine Patientendaten (Patienten-IDs, Varianten, Analysedaten) und keine Tokens/session_id im Log; R-SEC-3 gecachte Daten nur bei passender session_id und user_id (erfüllt, cache.rs:387).
- Frage, ob auch die Diagnosedetails von PluginEndpointError frei von Patientendaten sein sollen; unklar ist, ob der Host Details an den Client weitergibt.

### Decided

- R-SEC-1, R-SEC-2, R-SEC-3 übernommen; ARCH-SEC-003 bis -006 entfallen mit obiger Begründung.
- Diagnosedetails von Fehlern dürfen reine DB-UUIDs enthalten, aber nur, wenn das die Fehlerbehebung erleichtert; keine sonstigen Patienten- oder Variantendaten.
- Ob der Host Diagnosedetails an den Client weitergibt, kommt als Punkt in die Klärungs-Memo.

### Open

- Thema 6: Governance; ob die UUID-Ausnahme auch für Log-Ausgaben gilt.

## 2026-11-12 — Thema 6: Governance, Rückfrage zu ARCH-GOV-001

### Discussed

- Vorschlag: ARCH-GOV-001 geht im Abschnitt „Changing these rules“ des Templates und im Harness-Skill conflicts auf; ARCH-GOV-002 wird als Beschreibung in docs/techdocs/architecture.md neu gefasst; alle Regeln in einer Datei ohne Scopes. Der Projektinhaber fragte nach, was ARCH-GOV-001 besagt und wo es aufgeht.
- Vergleich: ARCH-GOV-001 verlangt bei Widerspruch zwischen Aufgabe, Regeln, Harness und Architektur, nicht allein zu entscheiden, sondern Konflikt, vermutete Ursache (Harness falsch kalibriert / Aufgabe passt nicht / Architektur veraltet) und Vorschlag zu nennen. Der Skill conflicts deckt das ab (anhalten, Konflikt und Regel nennen, Lösungen vorschlagen, Projektinhaber entscheidet) und geht weiter (betroffenen Teil nicht einmal vorläufig umsetzen; Ausnahme, Regeländerung oder Harness-Übergabe). Die drei Ursachenkategorien nennt er nicht ausdrücklich, aber mit den Lösungsarten (andere Umsetzung, Regeländerung, Harness-Änderung).

### Decided

- Open from 2026-11-12 (UUID im Log) resolved: Log-Ausgaben folgen derselben Regel wie Fehlerdetails (DB-UUIDs nur, wenn sie die Fehlerbehebung erleichtern).

### Open

- Entscheidung zu Thema 6 nach der Erläuterung.

## 2026-11-12 — Thema 6: Governance entschieden

### Discussed

- Nach der Erläuterung: Ohne Zusatzsatz entfällt ARCH-GOV vollständig. Der Projektinhaber hält die Ursachen-Einteilung für nicht mehr relevant, weil das Harness (Skill conflicts) mehr abdeckt.

### Decided

- ARCH-GOV-001 wird gestrichen; kein Zusatz zur Ursachen-Einteilung in „Changing these rules“. Konfliktbehandlung über das Harness.
- ARCH-GOV-002 wird keine Regel; die aktuelle Architekturbeschreibung kommt in docs/techdocs/architecture.md.
- Alle Regeln in einer Datei docs/development/architecture.md ohne Scope-Dateien (Vorschlag, keine Einwände).

### Open

- Entwurf von architecture.md zur Freigabe.

## 2026-11-12 — Freigabe und Umsetzung

### Discussed

- Der Projektinhaber gab den Entwurf von docs/development/architecture.md frei („so umsetzen“). Ergänzt: Die Backend-Dokumente (Cookbook, REST- und Datenbank-Plugin-Architektur, je EN und DE) werden unverändert nach docs/EZF-Backend_core_rules/ kopiert, damit sie im Repo verfügbar bleiben; der übrige Backend-Klon wird am Ende entfernt. Der String-Fehler des Ports SnvLoadSource wird gleich mit behoben.
- Umsetzung: Kopie mit README (Quelle EZF-Backend@DynamicRestAPI 9750cde, Pflegeregeln, bekannte Abweichungen); architecture.md verweist auf die Kopie. Architekturtest tests/implementation/unit/architecture_rules.rs (R-LAYER-1/2, R-ERR-3, R-CONC-3), zuerst rot an den zwei unwrap() in src/Api/mod.rs:66-67, danach grün. Beispiel-UUIDs über Uuid::from_u128. Port SnvLoadSource liefert SnvSourceError (QueryUnavailable, Database, InvalidResult); SnvLoadError::Source(SnvSourceError) und neu SnvLoadError::InvalidPayload(SnvLoadReadError), Tests zuerst angepasst. load_snv_data bildet Fehler je Art ab (403 owner_mismatch, 400 missing/duplicate, 503 cache_capacity, sonst 500 variant_filter_load_failed); Endpunkt-Tests in tests/implementation/integration/load_endpoint_errors.rs. Techdocs architecture.md und interfaces.md neu (Englisch gemäß docs.language), README/README_DE: tote Links ersetzt, Pfade und Testbefehle aktualisiert; tests/README.md angelegt.
- Befund außerhalb des Auftrags: filter_snv_data meldet snv_cache_owner_mismatch als 500; nach R-ERR-2 eher 403. Nicht geändert.

### Decided

- Entwurf von architecture.md freigegeben und verbindlich.
- Backend-Dokumente als unveränderte Kopie in docs/EZF-Backend_core_rules/.

### Open

- Ob snv_cache_owner_mismatch in filter_snv_data auf 403 umgestellt wird.

## 2026-11-12 — Abschluss

### Discussed

- Änderung auf main gemergt (c73d0b5) und gepusht; Backend-Klon entfernt, nur die Dokumentkopien in docs/EZF-Backend_core_rules/ bleiben.

### Decided

- Der Projektinhaber bestätigte TASK-014 als abgeschlossen; Release als Patch (0.9.95).

### Open

- Weiterhin offen, aber außerhalb dieses Tasks: snv_cache_owner_mismatch in filter_snv_data (500 statt 403).
