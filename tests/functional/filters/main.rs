//! Funktionaler Test: Welche Varianten behält ein Filter, und welche nicht?
//!
//! Er nimmt die Filtereinstellungen aus `ui_filter_settings.rs` (JSON wie von der UI), wendet
//! sie auf den Testdatensatz in `family_dataset.rs` an und zeigt eine Tabelle: pro Variante
//! "BLEIBT" oder "entfernt". Start: siehe `tests/README.md`.
#[allow(dead_code)]
#[path = "../../helpers/filter_fixtures.rs"]
mod common;
mod family_dataset;
#[allow(dead_code)]
#[path = "../../helpers/fake_host.rs"]
mod fake_host;
mod ui_filter_settings;

use family_dataset::{ ROWS, build_family, family_payload };
use base64::Engine;
use std::collections::BTreeSet;
use ui_filter_settings::{ expected_kept_positions, ui_filter_settings };
use VariantFilter::{
    Application::filter_engine::run_filter,
    Domain::SnvFilter::FilterSettings,
};

/// The start positions of the variants the surviving occurrences belong to.
fn positions_of(dataset: &VariantFilter::Domain::SnvDataset, occurrence_ids: &[uuid::Uuid]) -> BTreeSet<i64> {
    occurrence_ids
        .iter()
        .filter_map(|occurrence_id| dataset.raw_data.analysis_specific_variants.get(occurrence_id))
        .filter_map(|occurrence| {
            dataset.raw_data.simple_variants
                .values()
                .find(|variant| variant.variant_id == occurrence.variant_id)
        })
        .map(|variant| variant.start_position)
        .collect()
}

fn paint(code: &str, text: &str) -> String {
    if std::env::var_os("NO_COLOR").is_some() {
        text.to_owned()
    } else {
        format!("\x1b[{code}m{text}\x1b[0m")
    }
}

fn zyg(value: Option<&str>) -> String {
    value.map_or("-".to_owned(), str::to_owned)
}

/// Prints the result table: every variant of the family as kept or removed.
fn show_table(kept: &BTreeSet<i64>, reported_count: usize) {
    let expected = expected_kept_positions().map(|positions| positions.into_iter().collect::<BTreeSet<_>>());
    println!("\n=== Ergebnis ===");
    println!("Idx = Kind (Index), V = Vater, M = Mutter; '-' = Variante nicht vorhanden\n");
    println!(
        "{:<5} {:<6} {:<34} {:>6} {:<18} {:<4} {:<4} {:<4} {:<9} {}",
        "Pos", "Gen", "Konsequenz", "Tiefe", "ClinVar", "Idx", "V", "M", "Ergebnis", "Bemerkung"
    );
    println!("{}", "-".repeat(130));
    let mut index_candidates = 0;
    for row in ROWS {
        let is_kept = kept.contains(&row.pos);
        if row.index.is_some() {
            index_candidates += 1;
        }
        let verdict = if row.index.is_none() {
            paint("90", "(Eltern)")
        } else if is_kept {
            paint("1;32", "BLEIBT  ")
        } else {
            paint("31", "entfernt")
        };
        let mismatch = match &expected {
            Some(expected) if row.index.is_some() && expected.contains(&row.pos) != is_kept =>
                paint("1;33", if is_kept { "  <-- unerwartet behalten" } else { "  <-- unerwartet entfernt" }),
            _ => String::new(),
        };
        let depth = row.counts.map_or("-".to_owned(), |(reference, alt)| (reference + alt).to_string());
        let consequence = if row.consequences.is_empty() {
            "-".to_owned()
        } else {
            row.consequences.join("+")
        };
        println!(
            "{:<5} {:<6} {:<34} {:>6} {:<18} {:<4} {:<4} {:<4} {}  {}{}",
            row.pos, row.gene, consequence, depth, row.clinvar,
            zyg(row.index), zyg(row.father), zyg(row.mother), verdict, row.note, mismatch
        );
    }
    println!("{}", "-".repeat(130));
    println!(
        "{} von {} Index-Varianten bleiben (Antwort meldet {}).\n",
        kept.len(), index_candidates, reported_count
    );
    if let Some(expected) = expected {
        assert_eq!(kept, &expected, "Ergebnis weicht von expected_kept_positions() ab");
    }
}

fn print_settings(json: &serde_json::Value) {
    println!("\n=== Filtereinstellungen (JSON wie von der UI) ===");
    println!("{}", serde_json::to_string_pretty(json).unwrap());
}

/// Filter engine directly on the in-memory family (no load, no cache, no endpoint).
#[test]
fn which_variants_does_my_filter_keep() {
    let family = build_family();
    let json = ui_filter_settings(family.index, family.father, family.mother);
    print_settings(&json);

    let settings: FilterSettings = serde_json
        ::from_value(json)
        .expect("Die JSON-Einstellungen passen nicht zum Vertrag (Feldname oder Wert falsch)");
    let result = run_filter(&family.dataset, &crate::common::build_lookups(&family.dataset), &settings).unwrap_or_else(|error|
        panic!("Der Filter lehnt diese Einstellungen ab: {error:?}")
    );
    let kept = positions_of(&family.dataset, &result.occurrence_ids);
    show_table(&kept, result.kept_variant_count);
}

/// The same filter through the real endpoints: POST /loadSnvData, then POST /filterSnvData.
/// Only the database of the host is replaced by the family; cache, owner check, JSON
/// parsing, filter engine, and response serialization run as in production.
#[test]
fn which_variants_does_my_filter_keep_through_the_endpoints() {
    let family = build_family();
    let json = ui_filter_settings(family.index, family.father, family.mother);
    print_settings(&json);

    let payload = family_payload(&family);
    // Die gewählten Analysen stammen aus dem Payload der Familie.
    let pairs: Vec<(uuid::Uuid, uuid::Uuid)> = serde_json::from_str::<serde_json::Value>(&payload)
        .expect("Payload ist JSON")["selections"]
        .as_array()
        .expect("Payload hat selections")
        .iter()
        .map(|pair| (
            pair["patient_id"].as_str().and_then(|id| id.parse().ok()).expect("patient_id"),
            pair["analysis_id"].as_str().and_then(|id| id.parse().ok()).expect("analysis_id"),
        ))
        .collect();
    fake_host::set_fake_payload(payload);
    let plugin = fake_host::plugin_with_fake_database();

    let loaded = fake_host
        ::load_selections(&*plugin, "tester", "session-1", &pairs)
        .unwrap_or_else(|error| panic!("POST /loadSnvData schlug fehl: {error:?}"));
    println!("\nPOST /loadSnvData -> {}", loaded.status);
    println!("{}", String::from_utf8_lossy(&loaded.body));

    let filtered = fake_host
        ::filter_with(&*plugin, "tester", "session-1", &json)
        .unwrap_or_else(|error| panic!("POST /filterSnvData schlug fehl: {error:?}"));
    println!("POST /filterSnvData -> {}", filtered.status);
    let response: serde_json::Value = serde_json::from_slice(&filtered.body).expect("Antwort ist JSON");
    // The filter answer carries no rows; the table shows what the filter kept.
    let query = serde_json::json!({ "tablefilterquery": { "type": "object", "required": [], "properties": {
        "startrow": { "minimum": 0 }, "endrow": { "maximum": 1000 } } } });
    let raw_query = format!("table=patients&filter={}", base64::engine::general_purpose::STANDARD.encode(query.to_string()));
    let table = fake_host
        ::get_table(&*plugin, "tester", "session-1", Some(&raw_query))
        .unwrap_or_else(|error| panic!("GET /getSnvTable schlug fehl: {error:?}"));
    let table: serde_json::Value = serde_json::from_slice(&table.body).expect("Antwort ist JSON");
    let kept: BTreeSet<i64> = table["raw_data"]["simple_variants"]
        .as_object()
        .map(|variants| variants.values().filter_map(|v| v["start_position"].as_i64()).collect())
        .unwrap_or_default();
    show_table(&kept, response["kept_variant_count"].as_u64().unwrap_or(0) as usize);

    // Beide Wege müssen dasselbe Ergebnis liefern.
    let settings: FilterSettings = serde_json::from_value(json).expect("settings");
    let direct = positions_of(
        &family.dataset,
        &run_filter(&family.dataset, &crate::common::build_lookups(&family.dataset), &settings).expect("direct run").occurrence_ids
    );
    assert_eq!(kept, direct, "Endpunkt und direkter Filterlauf liefern verschiedene Varianten");
}
