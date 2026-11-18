# TASK-005 – Spec: SNV-Load über die REST-API bereitstellen

## Was und warum

`POST /loadSnvData` validiert eine Liste eindeutiger Patienten-IDs, verwendet
im Login-Modus den gehashten Session-Schlüssel und die verifizierte
Benutzer-ID und liefert Status, Load-ID, Generation, Patienten-/
Analyseauswahl, Variantenzahl, Annotationsnamen, serialisierte Cache-Größe,
End-to-End-Laufzeit und beschreibende Warnungen. Fehlende Analysen sollen ein
`200 OK` mit `status: "not_loaded"` sein; technische Fehler bleiben
Serverfehler.

## Schnittstellen / betroffene Dateien

- `Plugins/VariantFilter/src/Api/mod.rs`: Endpunkt-Deklaration in
  `manifest()` über den `PluginManifest`/`PluginEndpointDescriptor`-Vertrag
  (`UseCases::Plugin::ApiContract`), Tag „Genetic data“; Implementierung in
  `call_variant_filter_post_processing()`.

**Fehlende Analyse:** `load_snvs_with` (`src/Application/load.rs`) bricht den
Load ab, kehrt mit der `not_loaded`-Antwort zurück und veröffentlicht nichts;
der bisherige Cache bleibt unverändert (siehe `TASK-006`).

## Verifikation

Sieben API- und OpenAPI-Tests laufen sowohl mit `login_required,swagger` als
auch separat mit `no_login_required,swagger`. Der relevante
Orchestrierungsbereich erreichte in beiden Modi 60 von 60 Zeilen;
Requestvalidierung, atomarer Non-Load, erfolgreiche Publikation, technischer
Abort, Session-Schlüssel, Laufzeit sowie OpenAPI-Pfad, Request-Schema und
Statusantworten sind abgedeckt.
Die Tests `missing_analysis_returns_not_loaded_without_publishing` und
`missing_analysis_for_one_of_several_patients_keeps_the_previous_cache_unchanged`
(`tests/process_tracker_redesign.rs`) decken den Fehlerfall „fehlende Analyse“
ab, auch mit mehreren Patienten und vorhandenem Cache.
