# TASK-014 — Architekturregeln ins Claude-Harness-Format übertragen

## State

- Goal/Status: In Arbeit; Regeln werden aus der Plugin-Struktur des EZF-Backend (Branch DynamicRestAPI) abgeleitet und einzeln entschieden. Thema 1 entschieden.
- Next step: Thema 2 (Plugin-Vertrag und REST) entscheiden.
- Open:
  - Thema 2: Plugin-Vertrag und REST, inkl. Ort für SDK-/Host-Regeln (ARCH-API-004, ARCH-PLUG-004) (2026-11-12)
  - Thema 3: Nebenläufigkeit und Cancellation-Prüfungen in Laden/Filtern (2026-11-12)
  - Thema 4/5/6: Fehlerbehandlung inkl. unwrap() in src/Api/mod.rs:66-67, Sicherheit, Governance (2026-11-12)
  - SDK-Pin e7053b0 weicht von der Backend-Doku (f7ba132b) ab (2026-11-12)
- Decided:
  - Arbeitsweise: Regeln folgen der Plugin-Struktur des Backends, Einzelentscheidung je Regel (2026-11-12)
  - architecture.md verweist auf das Backend-Cookbook und enthält eigene prüfbare Regeln (2026-11-12)
  - Schichttabelle Entities <- Application <- Adapters/Api, Support nur aus Adapters, SDK nur in Adapters/Api/lib.rs (2026-11-12)
  - Domain/ befristete Ausnahme wie Entities; Überführung in TASK-015 (2026-11-12)
  - Architekturtest als Rust-Test nach Freigabe der Regeln (2026-11-12)
- References: docs/oldVersions/project-rules.md; EZF-Backend@DynamicRestAPI docs/DOMAIN_PLUGIN_COOKBOOK.md, REST_API_ARCHITECTURE.md, DATABASE_PLUGIN_ARCHITECTURE.md; TASK-015

State confirmed after entry 2026-11-12 — Thema 2: Rückfragen zu REST-Regeln, SDK-Pin und Außengrenze (a99684c83913)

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
