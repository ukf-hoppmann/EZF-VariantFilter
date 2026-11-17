//! Markdown report: inputs, one matrix per mode × topology, deviations, summary.

use crate::{
    oracle::{ Expect, Flags, Mode },
    runner::{ Cell, Outcome, Table },
};
use std::fmt::Write;

fn symbol(cell: &Cell) -> String {
    let base = match &cell.outcome {
        Outcome::Kept => "✓",
        Outcome::Rejected => "·",
        Outcome::Error(_) => "E",
    };
    match cell.expect {
        Expect::Invalid => format!("({base})"),
        Expect::Open => format!("[{base}]"),
        _ if cell.deviates() => format!("{base}!"),
        _ => base.to_owned(),
    }
}

pub fn render(tables: &[Table]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# MOI matrix – complex filter\n");
    let _ = writeln!(out, "Fixed inputs: `include_cnvs=false`, `stringent=false`, no simple/custom filters.");
    let _ = writeln!(out, "Variant(s) at chr7, gene `GENE1`. Genotypes: `het`, `hom`, `-` (variant not present = wild type); `*` = parent not selected.");
    let _ = writeln!(out, "Flags: `dn` = check_for_denovo, `V` = paternal_disease_known (Vater), `M` = maternal_disease_known (Mutter). Same letters as the genotype columns `V` (father) and `M` (mother).\n");
    let _ = writeln!(out, "Legend: `✓` kept, `·` rejected, `E` error, `!` = differs from the contract expectation, `(x)` = configuration invalid per contract (no expectation), `[x]` = case left open by the contract.\n");

    let mut deviations = Vec::new();
    let mut summary = Vec::new();

    for table in tables {
        let _ = writeln!(out, "## {} – {}\n", table.mode.name(), table.topology.name());
        let flag_labels: Vec<String> = Flags::all().iter().map(Flags::label).collect();
        let first = if table.mode == Mode::CompHet { "Components (father,mother)" } else { "Idx · V · M" };
        let _ = writeln!(out, "| {} | {} |", first, flag_labels.join(" | "));
        let _ = writeln!(out, "|---|{}|", vec!["---"; flag_labels.len()].join("|"));
        let (mut ok, mut dev, mut invalid, mut open) = (0, 0, 0, 0);
        for row in &table.rows {
            let cells: Vec<String> = row.cells.iter().map(symbol).collect();
            let _ = writeln!(out, "| {} | {} |", row.label, cells.join(" | "));
            for cell in &row.cells {
                match cell.expect {
                    Expect::Invalid => invalid += 1,
                    Expect::Open => open += 1,
                    _ if cell.deviates() => {
                        dev += 1;
                        deviations.push(format!(
                            "- {} / {} / flags `{}` / `{}`: engine {:?}, contract expects {:?}",
                            table.mode.name(),
                            table.topology.name(),
                            cell.flags.label(),
                            row.label,
                            cell.outcome,
                            cell.expect
                        ));
                    }
                    _ => ok += 1,
                }
            }
        }
        out.push('\n');
        summary.push((table.mode.name(), table.topology.name(), ok, dev, invalid, open));
    }

    let _ = writeln!(out, "## Summary\n");
    let _ = writeln!(out, "| Mode | Topology | matches contract | deviations | invalid config | open |");
    let _ = writeln!(out, "|---|---|---|---|---|---|");
    for (mode, topology, ok, dev, invalid, open) in &summary {
        let _ = writeln!(out, "| {mode} | {topology} | {ok} | {dev} | {invalid} | {open} |");
    }

    let _ = writeln!(out, "\n## Deviations from the contract ({})\n", deviations.len());
    if deviations.is_empty() {
        let _ = writeln!(out, "None.");
    }
    for line in deviations {
        let _ = writeln!(out, "{line}");
    }
    out
}
