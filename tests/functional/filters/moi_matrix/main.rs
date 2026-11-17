//! Functional check (owner-run, not part of `cargo test`): runs every complex filter
//! (DOM, REC, COMP_HET) over all Idx/V/M genotype combinations, all parent topologies and all
//! combinations of check_for_denovo / paternal_disease_known / maternal_disease_known, and
//! writes a Markdown matrix of what the filter keeps.
//!
//! cargo test --test moi_matrix -- [--mode dom|rec|comp_het|all]
//!     [--topology index|duo-father|duo-mother|trio|all] [--out report.md]

#[allow(dead_code)]
#[path = "../../../filter/common.rs"]
mod common;
mod genotypes;
mod oracle;
mod report;
mod runner;

use genotypes::Topology;
use oracle::Mode;

fn main() {
    let mut modes = Mode::ALL.to_vec();
    let mut topologies = Topology::ALL.to_vec();
    let mut out_path: Option<String> = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().unwrap_or_else(|| usage(&format!("{name} needs a value")));
        match arg.as_str() {
            "--mode" => {
                modes = match value("--mode").as_str() {
                    "dom" => vec![Mode::Dom],
                    "rec" => vec![Mode::Rec],
                    "comp_het" => vec![Mode::CompHet],
                    "all" => Mode::ALL.to_vec(),
                    other => usage(&format!("unknown mode `{other}`")),
                };
            }
            "--topology" => {
                topologies = match value("--topology").as_str() {
                    "index" => vec![Topology::Index],
                    "duo-father" => vec![Topology::DuoFather],
                    "duo-mother" => vec![Topology::DuoMother],
                    "trio" => vec![Topology::Trio],
                    "all" => Topology::ALL.to_vec(),
                    other => usage(&format!("unknown topology `{other}`")),
                };
            }
            "--out" => out_path = Some(value("--out")),
            // arguments cargo/libtest may pass along
            "--nocapture" | "--show-output" => {}
            "--help" | "-h" => usage(""),
            other => usage(&format!("unknown argument `{other}`")),
        }
    }

    let report = report::render(&runner::run(&modes, &topologies));
    match out_path {
        Some(path) => {
            std::fs::write(&path, &report).expect("report file must be writable");
            println!("report written to {path}");
        }
        None => print!("{report}"),
    }
}

fn usage(error: &str) -> ! {
    if !error.is_empty() {
        eprintln!("error: {error}\n");
    }
    eprintln!(
        "usage: cargo test --test moi_matrix -- [--mode dom|rec|comp_het|all] \
         [--topology index|duo-father|duo-mother|trio|all] [--out report.md]"
    );
    std::process::exit(if error.is_empty() { 0 } else { 2 });
}
