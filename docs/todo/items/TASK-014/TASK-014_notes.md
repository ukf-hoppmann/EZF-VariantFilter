# TASK-014 — Architekturregeln ins Claude-Harness-Format übertragen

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
