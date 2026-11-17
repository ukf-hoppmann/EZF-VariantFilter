//! HIER stellst du die Filter ein, genau so, wie sie von der UI als JSON kommen.
//!
//! Ändere einen Wert (z. B. `"impact_set": ["LOW"]` -> `["MED"]`), speichere die Datei und
//! starte den Test erneut: Die Ergebnistabelle zeigt dir sofort, welche Varianten bleiben.
//! Die Feldnamen und Werte sind die des Vertrags `docs/development/interfaces/filter-contract.md`.
use serde_json::{ Value, json };
use uuid::Uuid;

/// Die Filtereinstellungen, wie die UI sie an `POST /filterSnvData` schickt.
/// `index`, `father` und `mother` sind die UUIDs der drei Patienten des Testdatensatzes.
pub fn ui_filter_settings(index: Uuid, father: Uuid, mother: Uuid) -> Value {
    json!({
        "index_uuid": index.to_string(),

        "simple_filter_parameter": {
            "is_cnv_change_filter": false,   // nicht auswertbar (keine CNV-Daten) -> false lassen
            "min_cnv_gain": null,
            "min_cnv_loss": null,

            "is_panel_filter": false,        // true: nur Gene aus panel_gene_set
            "panel_gene_set": ["BRCA1", "TP53", "CFTR"],

            "is_lookup_filter": false,       // true: nur Gene aus lookup_gene_set
            "lookup_gene_set": ["APC"],

            "is_read_depth_filter": false,   // true: Tiefe >= min_read_depth (fehlende Tiefe bleibt!)
            "min_read_depth": 30,

            "is_gnomad_filter": false,       // nicht auswertbar (keine Frequenzspalte) -> false lassen
            "max_frequency": null,

            "is_impact_filter": true,        // true: nur Impact aus impact_set
            "impact_set": ["HIGH", "MED"]    // HIGH | MED | LOW | MODIFIER
        },

        "complex_filter_parameter": {
            // Ohne Eltern = nur Index; ein Elternteil = Duo; beide = Trio.
            // Eltern ausschalten: Wert auf null setzen.
            "paternal_uuid": father.to_string(),
            "maternal_uuid": mother.to_string(),
            "mode_of_inheritance": "DOM",    // DOM | REC | COMP_HET
            "check_for_denovo": true,        // false: de-novo-Varianten fallen weg (nur Duo/Trio)
            "paternal_disease_known": false,
            "maternal_disease_known": false,
            "stringent": false,              // true: Gen-MOI "unbekannt" entfernt alles (aktuell immer unbekannt)
            "include_cnvs": false
        },

        // Freie Spaltenfilter. Beispiel (zum Einschalten die Zeilen in die Liste kopieren):
        //   { "filter_column": "clinvar_significance", "data_type": "string",
        //     "operator": "in", "values": ["pathogenic", "likely_pathogenic"] }
        //   { "filter_column": "t_alt_count", "data_type": "integer",
        //     "operator": "between", "values": [20, 60] }
        "custom_filters": []
    })
}

/// Optional: Positionen (Spalte "Pos" der Tabelle), die du als Ergebnis ERWARTEST.
/// `None` = keine Erwartung, es wird nur angezeigt. Mit `Some(vec![1001, 1002])` markiert
/// die Tabelle zusätzlich, wo das Ergebnis von deiner Erwartung abweicht, und der Test
/// schlägt fehl.
pub fn expected_kept_positions() -> Option<Vec<i64>> {
    None
}
