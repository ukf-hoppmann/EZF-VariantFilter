//! Funktionaler Test: Welche Varianten behält ein Filter, und welche nicht?
//!
//! Er nimmt die Filtereinstellungen aus `ui_filter_settings.rs` (JSON wie von der UI), wendet
//! sie auf den Testdatensatz in `family_dataset.rs` an und zeigt eine Tabelle: pro Variante
//! "BLEIBT" oder "entfernt". Start: siehe `tests/README.md`.
#[allow(dead_code)]
#[path = "../../filter/common.rs"]
mod common;
mod family_dataset;
mod ui_filter_settings;

use family_dataset::{ ROWS, build_family };
use std::collections::BTreeSet;
use ui_filter_settings::{ expected_kept_positions, ui_filter_settings };
use VariantFilter::{
    Application::filter_engine::run_filter,
    Domain::SnvFilter::FilterSettings,
};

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

#[test]
fn which_variants_does_my_filter_keep() {
    let family = build_family();
    let json = ui_filter_settings(family.index, family.father, family.mother);
    println!("\n=== Filtereinstellungen (JSON wie von der UI) ===");
    println!("{}", serde_json::to_string_pretty(&json).unwrap());

    let settings: FilterSettings = serde_json
        ::from_value(json)
        .expect("Die JSON-Einstellungen passen nicht zum Vertrag (Feldname oder Wert falsch)");
    let result = run_filter(&family.dataset, &settings).unwrap_or_else(|error|
        panic!("Der Filter lehnt diese Einstellungen ab: {error:?}")
    );

    let kept: BTreeSet<i64> = result.raw_data.simple_variants
        .values()
        .map(|variant| variant.start_position)
        .collect();
    let expected = expected_kept_positions().map(|positions| positions.into_iter().collect::<BTreeSet<_>>());

    println!("\n=== Ergebnis ===");
    println!("Index = Kind, V = Vater, M = Mutter; '-' = Variante nicht vorhanden\n");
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
        "{} von {} Index-Varianten bleiben (Engine meldet {}).\n",
        kept.len(), index_candidates, result.kept_variant_count
    );

    if let Some(expected) = expected {
        assert_eq!(kept, expected, "Ergebnis weicht von expected_kept_positions() ab");
    }
}
