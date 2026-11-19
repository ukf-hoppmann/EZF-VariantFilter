//! Functional check (owner-run, not part of `cargo test`): runs every complex filter
//! (DOM, REC, COMP_HET) over all Idx/V/M genotype combinations, all parent topologies and all
//! combinations of check_for_denovo / paternal_disease_known / maternal_disease_known, and
//! writes a Markdown matrix of what the filter keeps. By default the report is stored as
//! `docs/test/filter_test/YYYY-MM-DD_moi_matrix[_<mode>][_<topology>][_N].md`.
//!
//! cargo test --test moi_matrix -- [--mode dom|rec|comp_het|all]
//!     [--topology index|duo-father|duo-mother|trio|all] [--out report.md | --stdout]

#[allow(dead_code)]
#[path = "../../../helpers/filter_fixtures.rs"]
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
    let mut to_stdout = false;
    let (mut mode_name, mut topology_name) = (String::new(), String::new());

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().unwrap_or_else(|| usage(&format!("{name} needs a value")));
        match arg.as_str() {
            "--mode" => {
                mode_name = value("--mode");
                modes = match mode_name.as_str() {
                    "dom" => vec![Mode::Dom],
                    "rec" => vec![Mode::Rec],
                    "comp_het" => vec![Mode::CompHet],
                    "all" => Mode::ALL.to_vec(),
                    other => usage(&format!("unknown mode `{other}`")),
                };
            }
            "--topology" => {
                topology_name = value("--topology");
                topologies = match topology_name.as_str() {
                    "index" => vec![Topology::Index],
                    "duo-father" => vec![Topology::DuoFather],
                    "duo-mother" => vec![Topology::DuoMother],
                    "trio" => vec![Topology::Trio],
                    "all" => Topology::ALL.to_vec(),
                    other => usage(&format!("unknown topology `{other}`")),
                };
            }
            "--out" => out_path = Some(value("--out")),
            "--stdout" => to_stdout = true,
            // arguments cargo/libtest may pass along
            "--nocapture" | "--show-output" => {}
            "--help" | "-h" => usage(""),
            other => usage(&format!("unknown argument `{other}`")),
        }
    }

    let report = report::render(&runner::run(&modes, &topologies));
    if to_stdout {
        print!("{report}");
        return;
    }
    let path = out_path.unwrap_or_else(|| default_report_path(&mode_name, &topology_name));
    if let Some(parent) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(parent).expect("report folder must be creatable");
    }
    std::fs::write(&path, &report).expect("report file must be writable");
    println!("report written to {path}");
}

/// `docs/test/filter_test/YYYY-MM-DD_moi_matrix[_<mode>][_<topology>].md`; an existing file
/// is never overwritten, a counter `_2`, `_3`, ... is appended instead.
fn default_report_path(mode: &str, topology: &str) -> String {
    let mut name = format!("{}_moi_matrix", chrono::Local::now().format("%Y-%m-%d"));
    for part in [mode, topology] {
        if !part.is_empty() && part != "all" {
            name.push('_');
            name.push_str(part);
        }
    }
    let folder = format!("{}/docs/test/filter_test", env!("CARGO_MANIFEST_DIR"));
    let mut path = format!("{folder}/{name}.md");
    let mut counter = 2;
    while std::path::Path::new(&path).exists() {
        path = format!("{folder}/{name}_{counter}.md");
        counter += 1;
    }
    path
}

fn usage(error: &str) -> ! {
    if !error.is_empty() {
        eprintln!("error: {error}\n");
    }
    eprintln!(
        "usage: cargo test --test moi_matrix -- [--mode dom|rec|comp_het|all] \
         [--topology index|duo-father|duo-mother|trio|all] [--out report.md | --stdout]"
    );
    std::process::exit(if error.is_empty() { 0 } else { 2 });
}
