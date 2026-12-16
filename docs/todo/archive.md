# Project Backlog Archive

Completed and rejected work items, moved unchanged from `TODO.md` after the
project owner's decision.

Format: Claude_Harness backlog format version 3. The rules are defined in
`docs/techdocs/interfaces.md` of the ToDo Viewer.

## Work items

- `TASK-052` **Spaltendefinition der Variantentabelle ausliefern (`GET /getSnvColumns`)**
  - Uid: ad469d28-1d4f-42b8-aff0-ba93a6c63f19.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-12-14.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Ein neuer Endpunkt `GET /getSnvColumns` liefert die
    Spaltendefinition des geladenen Bestands der Sitzung mit seiner
    Ladegeneration: je Spalte Pfad, Gruppe, Anzeigename, Typ und bei `enum`
    die möglichen Werte, wie in der Spec von `STORY-012` festgelegt. Die
    Definition wird einmal beim Laden gebaut und mit dem Datensatz gehalten.
  - Completion criteria: 1. `GET /getSnvColumns` ist im Manifest deklariert und liefert
       `{ generation, columns }` in der Form der Spec.
    2. Die Definition enthält alle Spalten des geladenen Bestands
       (Variantenfelder, gemeinsame Annotationen, je Patient die
       individuellen) in der festgelegten Reihenfolge, auch solche ohne Wert
       auf einer Seite.
    3. Sie wird beim Laden gebaut und gehört zum `raw`-Eintrag (R-CACHE-4);
       eine Anfrage baut nichts.
    4. Ohne geladenen Bestand, bei fremdem Besitzer und bei Abbruch antwortet
       der Endpunkt mit den vorhandenen Fehlereinträgen.
    5. Interface-Doku, technische Doku und Tests sind im selben Schritt
       aktualisiert.
  - Summary: Die UI erfährt hier einmal je Ladevorgang, welche Spalten die
    Tabelle hat, wie sie heißen und welchen Typ sie haben, damit AG Grid
    passende Filter anbieten kann.
  - Resolution: Vom Projektinhaber am 2026-12-15 bestätigt.

- `TASK-053` **Tabellenseite in Zeilenform ausliefern (`GET /getSnvTable`)**
  - Uid: 9339e940-9283-4f89-a376-a3f68c7a348b.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-12-14.
  - Priority: Important.
  - Dependencies: `TASK-052`.
  - Goal: `GET /getSnvTable` liefert die Zeilen einer Seite in der
    Zeilenform von `STORY-012` (`variant`, `general` als Listen,
    `specific` je Patient, typisierte Werte) statt `raw_data`, dazu die
    Ladegeneration; die Tabellenabfrage benennt Spalten mit ihrem Pfad
    statt der Schlüssel mit `:`.
  - Completion criteria: 1. Die Antwort enthält `source`, `total`, `offset`, `generation` und
       `rows` in Tabellenreihenfolge in der Form der Spec; `raw_data` und
       `variant_ids` entfallen.
    2. Werte sind typisiert, wo das Backend den Typ kennt, und stimmen mit
       dem Typ der Spaltendefinition überein; sonst Text.
    3. Sortierung und Filter der Tabellenabfrage nehmen den Pfad einer
       Spalte; die Schlüssel mit `:` werden nicht mehr angenommen; ein
       unbekannter Pfad ist `InvalidTableQuery`.
    4. Zeilen werden je Seite per Lookup aus dem Datensatz gelesen
       (R-CACHE-1, R-CACHE-4, R-CACHE-5).
    5. Tests belegen die Trennung von gemeinsamen und individuellen Werten
       je Patient, die Vereinigung abweichender gemeinsamer Werte und die
       fehlenden Schlüssel von Patienten ohne die Variante; Interface-Doku
       und technische Doku sind aktualisiert.
  - Summary: Die Tabelle bekommt je Variante eine Zeile mit den gemeinsamen
    Annotationen einmal und den individuellen je Patient, in einer Form,
    die AG Grid direkt verwenden kann.
  - Resolution: Vom Projektinhaber am 2026-12-15 bestätigt.

- `TASK-054` **`POST /filterSnvData` meldet nur noch das Ergebnis, ohne Zeilen**
  - Uid: 04f4fca5-5c08-40b4-a331-e63e3e1ad9cf.
  - Type: Task.
  - Parent: `STORY-012`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-12-14.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: `POST /filterSnvData` wendet den Filter an (oder setzt ihn mit
    `null` zurück) und antwortet nur mit der Rückmeldung (Quelle, Anzahl
    der verbleibenden Varianten, Ladegeneration), ohne `raw_data`. Zeilen
    liefert allein `GET /getSnvTable`.
  - Completion criteria: 1. Die Antwort enthält keine Datensätze mehr; ihre Felder sind in der
       Interface-Doku festgelegt.
    2. Das Filtern, das Zurücksetzen und die Fehlerfälle verhalten sich
       sonst unverändert.
    3. Nicht mehr gebrauchter Code für das Schreiben der Datensätze in der
       Filterantwort ist entfernt, soweit ihn sonst niemand nutzt.
    4. Filtervertrag, technische Doku und Tests sind aktualisiert.
  - Summary: Filtern und Anzeigen werden sauber getrennt: Der Filter meldet
    nur, dass er fertig ist; die Tabelle holt ihre Zeilen selbst.
  - Resolution: Vom Projektinhaber am 2026-12-15 bestätigt.

- `STORY-006` **Fehler einheitlich melden: ein Schlüssel-Enum, eine Übersetzung**
  - Uid: b89d231e-dd80-4777-a1c4-01ac4631e95d.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Erneut vom Projektinhaber am 2026-12-10 bestätigt (nach Wiedereröffnung für TASK-051); erste Bestätigung am 2026-11-16.

- `TASK-051` **Fehler mit Darstellungshinweis (`display_handling`) melden**
  - Uid: 68399720-8b48-4ad4-9dd5-b1d987f35471.
  - Type: Task.
  - Parent: `STORY-006`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 bestätigt.

- `TASK-012` **Inline-Tests im VariantFilter nach tests/ verschieben**
  - Uid: e4bf0fd7-9a0e-4ad1-b597-a8fa50176680.
  - Type: Task.
  - Parent: None.
  - Status: Completed.
  - Created: 2026-09-23.
  - Area: VariantFilter.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Alle Tests des VariantFilter-Plugins liegen in der Struktur von
    `tests/README.md` (`tests/implementation/unit/`,
    `tests/implementation/integration/`, `tests/functional/`, gemeinsame
    Helfer in `tests/helpers/`), sodass sie an einem Ort auffindbar und
    ausführbar sind; Tests prüfen öffentliche Verträge statt Interna.
  - Completion criteria: `src/` enthält kein `#[cfg(test)]` mehr, abgesichert
    durch einen Test in `tests/implementation/unit/architecture_rules.rs`;
    alle 62 Inline-Tests (`Domain/Moi.rs` 29, `Application/filter_settings.rs`
    15, `Domain/Derived.rs` 5, `Application/cache.rs` 4,
    `Application/filtered_cache.rs` 4, `lib.rs` 3, `Api/mod.rs` 1,
    `Adapters/Reading/Molgen.rs` 1) sind verschoben, auf die öffentliche
    Schnittstelle umgeschrieben oder begründet entfernt; die alten Testdateien
    direkt in `tests/` und in `tests/filter/` sind in die neue Struktur
    umgezogen; eine Zuordnungsliste alt → neu steht in den Notizen;
    `tests/README.md` beschreibt den neuen Stand; `cargo test` besteht.
  - Summary: Aufräumarbeit: Inline-Tests aus den Quelldateien und die alten
    Testdateien in die einheitliche Teststruktur bringen und dabei möglichst
    über öffentliche Verträge testen.
  - Resolution: Vom Projektinhaber am 2026-11-19 bestätigt; die namensgleichen
    Testpaare sind keine Duplikate und bleiben, Merge in `main` freigegeben.

- `STORY-001` **SNV-Rohdaten benutzerbezogen laden und cachen**
  - Uid: 8d05df13-9f35-4d63-bf5d-199dc979e95f.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
    wird nicht begrenzt.
  - Summary: Nutzer können SNV-Rohdaten mehrerer Patienten laden; die Daten
    liegen danach isoliert im eigenen Cache und werden bei einem neuen Load
    atomar ersetzt.
  - Resolution: Vom Projektinhaber am 2026-11-18 bestätigt. Das Kriterium zur
    Cache-Größe wurde an den Stand nach `TASK-034` angepasst; `TASK-007`
    (explizite Analyseauswahl) hängt jetzt unter `EPIC-001`.

- `TASK-005` **SNV-Load über die REST-API bereitstellen**
  - Uid: 8fd60842-d497-4ef7-bf18-aa04a6793774.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
    den SNV-Load für ausgewählte Patienten auslöst. Der Fehlerfall „fehlende
    Analyse“ (`TASK-006`) ist behoben und getestet; wartet auf Bestätigung.
  - Resolution: Vom Projektinhaber am 2026-11-18 bestätigt.

- `TASK-006` **Toten Abbruchpfad in loadSnvData korrigieren**
  - Uid: d060cb1b-318a-433c-8294-373000e66aa0.
  - Type: Task.
  - Parent: `STORY-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Summary: Der Abbruchpfad bei fehlender Analyse war im aktuellen Code
    bereits behoben (`load_snvs_with` kehrt mit der „not loaded“-Antwort
    zurück). Ergänzt wurde ein Test für den Fall mehrerer Patienten, bei dem
    der bisherige Cache unverändert bleibt; alle Tests sind grün.
  - Resolution: Vom Projektinhaber am 2026-11-18 bestätigt.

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

- `TASK-025` **Restructure the filter engine around an IFilter trait**
  - Uid: 2a8ea14d-0f5f-4a02-9892-a4385ed71656.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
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
  - Resolution: Confirmed by the project owner on 2026-11-17.

- `TASK-026` **Read the plugin settings from a configuration file**
  - Uid: 941f8315-f75a-4b03-b02b-58501e872ab2.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
  - Area: VariantFilter / Configuration.
  - Priority: Normal.
  - Dependencies: `TASK-025`.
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
  - Resolution: Confirmed by the project owner on 2026-11-17.

- `TASK-027` **Filters declare the annotations they read; typed columns and allocation-free keys**
  - Uid: b4bb49f6-8595-4069-b2ca-01fe4cb18000.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
  - Area: VariantFilter / Filter engine.
  - Priority: Normal.
  - Dependencies: `TASK-025`.
  - Goal: A filter request prepares only the annotations the active filters
    declare, only for the index candidates, in typed per-candidate columns.
    Variant matching needs no string copies. Parents are looked up only for
    candidates that reach the MOI filter. Results do not change.
  - Completion criteria: 1. `IFilter` exposes the annotation names a filter
    reads; the context materializes only those.
    2. Filters read typed values from columns; no string-keyed map lookup
    and no string clone per row and filter.
    3. `SnvKey` matching uses borrowed strings (chromosome, position, and
    the two alleles as references), without copying. The stored allele
    hashes are not used (verified: they come from an undocumented database
    column and the test fixtures set them to zero).
    4. The existing filter tests and the MOI matrix check give the same
    results; the benchmark of `TASK-021` shows the effect.
  - Summary: Prepare only what the active filters need instead of every
    annotation of every patient; the main saving for large datasets.
  - Resolution: Confirmed by the project owner on 2026-11-17.

- `TASK-028` **The SNV cache hands out the dataset by shared reference**
  - Uid: aedba25f-3217-4072-8ce2-1d81564e859f.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
  - Area: VariantFilter / Cache.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Reading the SNV cache no longer deep-copies the whole dataset.
    `SnvCacheStore::current` returns the entry with the dataset behind a
    shared reference (`Arc`), so a filter request costs no copy of the
    dataset, and the lock is held only to clone that reference (R-CONC-1,
    R-CACHE-2). Behavior and responses do not change.
  - Completion criteria: 1. The dataset of a cache entry is held in an `Arc`;
       `current` clones the reference, not the data, while the lock is held
       (R-CACHE-2).
    2. A test shows that two reads of the same entry share one dataset (same
       allocation) and that publishing a new load does not change a dataset
       that a running request still holds.
    3. All existing tests give the same results; the cache size estimate and
       the eviction rules do not change.
    4. The measurement of the copy (10,000 index variants: 0.25 s and 231 MB;
       50,000: 1.13 s and 963 MB on generated data) is repeated and the result
       is recorded.
    5. The technical docs and the interface docs describe the shared
       reference.
  - Summary: Every filter request currently copies the whole cached dataset,
    and does so while holding the cache lock. This task removes that copy.
  - Resolution: Confirmed by the project owner on 2026-11-17.

- `TASK-029` **Keep the filtered result as surviving occurrence ids and read the response from the cached dataset**
  - Uid: fc17a4dd-9d6f-438b-9d8e-7cfbb4ef02d2.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
  - Area: VariantFilter / Filter engine.
  - Priority: Important.
  - Dependencies: `TASK-028`.
  - Goal: A filter run returns only the ordered ids of the surviving
    occurrences. The filtered-result cache keeps these ids (with the load
    generation, the settings fingerprint, and the owner) and acts as a lookup:
    the response, or later a page of it (`TASK-010`), is read from the SNV
    cache's dataset by these ids. The trimmed copy of the data
    (`trim_to_occurrences`), its clone for the cache, and the intermediate JSON
    tree disappear. The REST response keeps its shape (R-CACHE-1, R-CACHE-3).
  - Completion criteria: 1. `run_filter` returns the surviving occurrence
    ids in a defined, deterministic order (for pagination); `trim` is
    removed.
    2. The filtered-result cache entry holds only identity data (ids, count,
    generation, fingerprint, owner) and no `SnvRawData` (R-CACHE-1).
    3. The response is written from the cached dataset by lookup of the ids,
    with the same JSON shape as today, without an intermediate `SnvRawData`
    or `serde_json::Value`.
    4. A filtered result whose generation differs from the current dataset,
    or whose dataset is gone, counts as not found; the owner checks stay
    (R-CACHE-3, R-SEC-3).
    5. The annotations of the surviving occurrences are found without a pass
    over the whole annotation map once an occurrence-to-annotation index
    exists (`TASK-022`); until then at most one such pass, stated in the
    plan.
    6. The existing filter and endpoint tests give the same response content
    on their fixtures; new tests cover the ids, the order, the generation
    check, and the response built from ids.
    7. Time and memory of a request are measured before and after on
    generated data and recorded.
    8. The filter contract, the technical docs, and the interface docs
    describe the new structure.
  - Summary: Instead of copying the surviving variants twice, the filter keeps
    only their ids; the cache is a lookup into the cached dataset. This saves
    the trimming and the copies and is the basis for pagination.
  - Resolution: Confirmed by the project owner on 2026-11-17.

- `TASK-021` **Benchmark the filter engine with generated trio data**
  - Uid: df5bab9f-d13a-4388-9296-f85749f10547.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-17.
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
       100,000 index variants and prints setup time, filter time, and extra
       memory.
    3. The README of `tests/` explains how to run it.
    4. A first result for the current engine is stored in the item's notes.
  - Summary: Generated test data and a benchmark to see whether the filter
    changes really help for large variant counts.
  - Resolution: Vom Projektinhaber am 2026-11-18 bestätigt.

- `TASK-032` **Validate the raw data in linear time**
  - Uid: 9f8eb331-d5b6-4d92-b0f8-c2b5ebea90ab.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-18.
  - Area: VariantFilter / Domain.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: Building a dataset (`SnvDataset::try_from_raw_data`, which calls
    `SnvRawData::validate`) grows in step with the data. The check that every
    occurrence resolves to exactly one `simple_variants` record no longer
    scans all simple variants for each occurrence.
  - Completion criteria: 1. The check counts the simple variants per variant
       once (one pass, then a lookup per occurrence) and gives the same errors
       as before, including `InvalidSimpleVariantCount` with its count.
    2. The existing validation tests give the same results; a new test covers
       zero, one, and two simple variants for one variant.
    3. The benchmark of `TASK-021` is run before and after and both results
       are recorded (before: setup 0.39 s at 10,000 and 92 s at 100,000 index
       variants).
    4. The technical docs match, if they describe the validation.
  - Summary: The dataset build takes 92 s for 100,000 index variants because
    the validation scans all simple variants for every occurrence. This task
    makes it a single pass so larger datasets can be loaded and measured.
  - Resolution: Vom Projektinhaber am 2026-11-18 bestätigt.

- `TASK-022` **Build the filter lookup data once per dataset**
  - Uid: cc895c7d-78ec-443d-9852-aa5a9eec5f65.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-18.

- `TASK-030` **Check custom filter columns without scanning every annotation**
  - Uid: 2be6217a-de0d-43ec-8d93-5567e1ac3e1b.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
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
  - Resolution: Folded into `TASK-022` and closed together with it; confirmed by the project owner on 2026-11-18.

- `TASK-024` **Estimate the size of a cache entry without building JSON**
  - Uid: 3969f1d5-52d5-4c98-945b-0cc6a7e3a590.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Rejected.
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
  - Resolution: Rejected by the project owner on 2026-11-18: the size
    estimate and the byte budget of the SNV cache are removed instead of
    made cheaper (see `TASK-034`).

- `TASK-034` **Remove the byte budget and `cache_size_bytes` of the SNV cache**
  - Uid: 3e2444ea-4481-412b-9f56-d0eec3d4e17f.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: No.
  - Status: Completed.
  - Created: 2026-11-18.
  - Area: VariantFilter / Cache.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The SNV cache no longer estimates the size of an entry. It is bounded
    by idle TTL and number of sessions only; datasets are agreed to stay at about
    10,000 index variants. A load logs its variant count and the number of
    sessions and warns above 10,000 variants, so a later memory crash can be
    traced to its cause. Nothing is limited or rejected.
  - Completion criteria: 1. `serialized_footprint`, `SerializedFootprint`,
       `SnvLookups::estimated_bytes`, `estimate_entry_bytes`, and the byte logic
       of `evict_until_room` and `publish` are gone; the SNV cache has its own
       policy with TTL and session count; `snv_cache.max_bytes` is no setting
       any more (an old settings file only gets the "unknown key" warning).
    2. `cache_size_bytes` is no field of the load response.
    3. A load with more than 10,000 variants is published like any other; it
       logs a warning without patient or variant data (R-SEC-2).
    4. R-CONC-4 and R-CACHE-4 of the architecture rules, the interface docs,
       and the technical docs match; all tests pass.
  - Summary: Replaces the rejected `TASK-024`. Instead of making the size
    estimate cheaper, the owner removes it: the byte budget is not needed at
    10,000 variants, and a log line lets us notice when it becomes needed.
  - Resolution: Confirmed by the project owner on 2026-11-18.

- `TASK-023` **Run the per-variant filter pass on several threads**
  - Uid: 93be7b62-a652-4c0d-a48a-8ce60f9d6402.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Summary: Implemented: `filter.threads` / `VARIANT_FILTER_FILTER_THREADS`
    (default 1) lets the per-variant pass use several threads; result and
    order equal the single-thread run. On 100,000 index variants the pass
    took 0.07 s instead of 0.17 s (4 threads), but the request is dominated
    by the data preparation (1.5 s), which stays on one thread.
  - Resolution: Confirmed by the project owner on 2026-11-18.

- `TASK-010` **Paginierte Filter-API bereitstellen**
  - Uid: 7e34584f-55bf-4f24-9d3e-5ae7840264d6.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-19.

- `TASK-020` **COMP_HET im Duo: Known-Disease-Flag des Elternteils auswerten**
  - Uid: 36e3a233-930c-46e9-98f0-c7bb15e42d2a.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-19 bestätigt. Fix und Umbau (gemeinsame Known-Regel, Vererbung je Variante einmal ermittelt) in einer Änderung umgesetzt und in `main` gemergt.

- `TASK-031` **Remove the GET /getSnvCache stopgap and the leftovers of the former result path**
  - Uid: a553a539-0555-4a99-9689-47b8627a2267.
  - Type: Task.
  - Parent: `STORY-002`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-18.
  - Area: VariantFilter / Cleanup.
  - Priority: Normal.
  - Dependencies: None.
  - Goal: The code that only tests or the former trimmed-result path still
    use is removed, so the code matches R-CACHE-1 to R-CACHE-3. The stopgap
    `GET /getSnvCache` is removed as well, because the owner no longer needs it.
  - Completion criteria: 1. `GET /getSnvCache` is removed from the endpoint
       list, the handler, the manifest, the test fake host, and the technical
       and interface docs (REST architecture and plugin cookbook, both
       languages). Done.
    2. `FilterResultResponse` (Domain) is removed; the response shape lives
       in the test helpers. Done.
    3. `FilterMain::filter_count` is removed. Done.
    4. `annotations_for_occurrence` is removed from production code; the
       tests use a test helper; the doc comments match. Done.
    5. `ResolvedSettings::log_lines` and the alias `VariantFilterPlugin` are
       removed; the settings test reads `value_lines`. Done.
    6. The tests that use these items are updated; `cargo test` is green.
       Done.
  - Summary: Five leftovers of the earlier architecture that only tests used
    or nobody used are removed, and so is the stopgap endpoint
    `GET /getSnvCache` with its dead dependents.
  - Resolution: Vom Projektinhaber am 2026-11-19 bestätigt. `GET /getSnvCache` und die Reste des früheren Ergebnispfads sind entfernt.

- `STORY-002` **Gecachte SNVs filtern und tabellarisch bereitstellen**
  - Uid: 99b30a6b-489f-4ab3-9567-9431b69efa44.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-19 bestätigt. Alle Pflicht-Kinder sind abgeschlossen; `POST /filterSnvData` und `GET /getSnvTable` decken Filterung und paginierten Abruf ab.

- `TASK-041` **Entscheiden, wie eine Zeile der ungefilterten Tabelle ihrem Patienten zugeordnet wird**
  - Uid: 39482151-80cd-4501-8cda-370e820c1538.
  - Type: Task.
  - Parent: `STORY-009`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-25.
  - Priority: Important.
  - Dependencies: None.
  - Goal: Entscheiden, was eine Zeile der ungefilterten Tabelle ist (ein Vorkommen
    oder ein Vorkommen zusammen mit einem Patienten), wie ihr Patient
    bestimmt wird, wenn eine Analyse mehreren Patienten gehört, und was der
    Cache der Tabellensicht dafür hält – bevor die Quelle gebaut wird.
  - Completion criteria: 1. Der Projektinhaber hat die Zeilenidentität, die Standardreihenfolge der
       Zeilen und das Verhalten bei einem Vorkommen mehrerer Patienten
       entschieden.
    2. Die nötigen Änderungen an R-CACHE-1 und R-CACHE-5 sind entschieden und
       nach der Freigabe des Projektinhabers in die Architekturdatei
       geschrieben.
    3. Die Spec von `STORY-009` nennt das Ergebnis.
  - Summary: Entscheidungsaufgabe: Die Tabellensicht hält heute nur Vorkommens-IDs, aber
    ein Vorkommen kann mehreren Patienten gehören. Die Antwort bestimmt, wie
    die ungefilterte Tabelle gebaut wird.
  - Resolution: Vom Projektinhaber am 2026-11-26 bestätigt. Zeile = Variante mit allgemeinen und patientenspezifischen Annotationen, Reihenfolge, Spaltenschlüssel, erstes Vorkommen und Ladefehler bei geteilter Analyse entschieden; R-CACHE-5 neu gefasst; alles in der Spec von `STORY-009`, Umsetzung in `TASK-042`, `TASK-045`, `TASK-046`.

- `TASK-038` **Sitzung merkt sich, was geladen wurde und welcher Filter gilt**
  - Uid: 9b4ebc31-cb56-4c39-b7f7-a613e7dfc542.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-27.

- `TASK-048` **Ein Cache je Sitzung mit Teilcaches und eigenen Timern**
  - Uid: c1327f8b-4b19-47ac-859e-d6f4664cd079.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-27.

- `TASK-039` **Laufenden Ladevorgang im Sitzungsstand anzeigen**
  - Uid: 695f4bdf-b6c0-4635-b5b9-5b260b6a76aa.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: No.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-27.

- `TASK-040` **Endpunkt für den Sitzungsstand mit Doku und Tests bereitstellen**
  - Uid: 137f8e53-74d6-4614-b6bb-37590ac7c8cd.
  - Type: Task.
  - Parent: `STORY-007`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-27.

- `STORY-007` **Aktuellen Stand der Sitzung abfragen: Was ist geladen, welcher Filter gilt?**
  - Uid: 53d28661-5b90-48f9-b299-e43a96c2bfe1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Confirmed by the project owner on 2026-11-27.

- `TASK-046` **Ladefehler, wenn eine Analyse mehreren Patienten gehört**
  - Uid: 3cf7d928-482c-4178-a702-d30e9c4db4b6.
  - Type: Task.
  - Parent: `STORY-011`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-27 bestätigt.

- `TASK-045` **Beim Laden festlegen, welche Annotationen patientenspezifisch sind**
  - Uid: cac48be9-48dc-4a19-9e2c-7926f4932247.
  - Type: Task.
  - Parent: `STORY-011`.
  - Required for parent: Yes.
  - Status: Completed.
  - Created: 2026-11-26.
  - Priority: Important.
  - Dependencies: `TASK-046`.
  - Goal: Beim Laden wird jede Annotation als patientenspezifisch (zum Beispiel
    Zygosität, Lesetiefe) oder allgemein eingeordnet. Welche Namen
    spezifisch sind, steht in der Konfiguration; alles andere ist allgemein.
    So lassen sich beide Teile ändern, ohne den Code zu ändern. Damit kann
    eine Zeile eine Variante mit ihren allgemeinen Annotationen und den
    spezifischen Annotationen je Patient sein.
  - Completion criteria: 1. Die Konfiguration (`VariantFilter.VariantFilter.config.json`) nennt die
       patientenspezifischen Annotationsnamen (nur ausgeschriebene Namen)
       als Pflichteintrag; fehlt er, wird beim initialen Einlesen ein
       Konfigurationsfehler gemeldet, ist er leer, eine Warnung. Vorlage und
       `configuration.md` sind angepasst.
    2. Das Laden ordnet jede Annotation danach ein; spezifische Annotationen
       bleiben je Patient getrennt, allgemeine stehen je Variante einmal.
    3. Zwei verschiedene Werte einer patientenspezifischen Annotation an einem
       Vorkommen werden als Datenfehler gemeldet (allgemeine Annotationen
       dürfen mehrere Werte haben). Allgemeine Annotationen kommen über eine eigene
       Lookup-Map je Variante (nur Ids, beim Laden gebaut, R-CACHE-4); weichen
       Patienten voneinander ab, geht eine Sammelwarnung nach dem Laden an die
       UI. Die Filter-Engine nutzt die neuen Maps. Beides ist
       getestet.
    4. Der Rohcache bleibt unverändert; Doku und Tests decken die Einordnung
       ab.
  - Summary: Eine Liste in der Konfiguration sagt, welche Annotationen je Patient
    verschieden sind; der Rest gilt als allgemein und steht je Variante nur
    einmal.
  - Resolution: Vom Projektinhaber am 2026-11-27 bestätigt.

- `STORY-011` **Datenhaltung: gemeinsame und patientenindividuelle Annotationen sauber getrennt halten**
  - Uid: 0be7448d-af5d-4e1a-add4-cd663516d564.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-27 bestätigt.

- `TASK-042` **Ungefilterte Tabelle umsetzen: Quelle aus dem Sitzungsstand, Zeile je Variante**
  - Uid: 6e0a3296-f8ee-410b-803f-e889fb628ec2.
  - Type: Task.
  - Parent: `STORY-009`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-30 bestätigt.

- `STORY-009` **Geladene Varianten aller Patienten ohne Filter in der Tabelle anzeigen**
  - Uid: 3b8cfafc-35d8-4fda-a618-bcae749ad2fd.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-11-30 bestätigt.

- `TASK-007` **Explizite Analyseauswahl in UI und API bereitstellen**
  - Uid: 4c338274-154f-49fd-be12-3da239334804.
  - Type: Task.
  - Parent: `EPIC-004`.
  - Required for parent: No.
  - Status: Rejected.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 zurückgewiesen: ersetzt durch `STORY-008`; die dafür relevanten Inhalte sind dorthin übertragen.

- `TASK-047` **Automatische Analyseauswahl: die neueste nach `created_at`**
  - Uid: 93af0004-1102-4187-aa99-b79aa5af4e6b.
  - Type: Task.
  - Parent: `EPIC-001`.
  - Required for parent: No.
  - Status: Rejected.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 zurückgewiesen: ersetzt durch `STORY-008`; die dafür relevanten Inhalte sind dorthin übertragen.

- `TASK-049` **Analysen eines Patienten abfragen (`GET /getPatientAnalyses`)**
  - Uid: f41b6a06-baed-40d3-aff7-bf87c25c3167.
  - Type: Task.
  - Parent: `STORY-008`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 bestätigt. Die SQL-Dateien prüft er gegen MolgenDB, sobald die UI so weit ist, und meldet sich bei Fehlern.

- `TASK-050` **Gezielt die gewählte Analyse laden (`POST /loadSnvData` mit `selections`)**
  - Uid: 7344117a-6044-496a-984b-660681772878.
  - Type: Task.
  - Parent: `STORY-008`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 bestätigt. Die SQL-Dateien prüft er gegen MolgenDB, sobald die UI so weit ist, und meldet sich bei Fehlern.

- `STORY-008` **Analysen eines Patienten anbieten und gezielt laden**
  - Uid: 0c310a40-cdf7-4c91-bb6d-a3fa059e89f1.
  - Type: Story.
  - Parent: `EPIC-001`.
  - Required for parent: Yes.
  - Status: Completed.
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
  - Resolution: Vom Projektinhaber am 2026-12-10 bestätigt. Die SQL-Dateien prüft er gegen MolgenDB, sobald die UI so weit ist.
