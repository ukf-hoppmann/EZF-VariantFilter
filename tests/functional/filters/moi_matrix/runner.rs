//! Runs the engine over the whole matrix: genotype rows × the 8 flag combinations, per
//! mode and topology.

use crate::{
    common::minimal_settings,
    genotypes::{ Family, Topology, Z, build_pair, build_single },
    oracle::{ self, Expect, Flags, Mode },
};
use std::collections::BTreeSet;
use VariantFilter::{
    Application::filter_engine::run_filter,
    Domain::{ SnvDataset, SnvFilter::ModeOfInheritance },
};

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Outcome {
    Kept,
    Rejected,
    Error(String),
}

pub struct Cell {
    pub flags: Flags,
    pub outcome: Outcome,
    pub expect: Expect,
}

impl Cell {
    pub fn deviates(&self) -> bool {
        match (self.expect, &self.outcome) {
            (Expect::Keep, Outcome::Kept) | (Expect::Reject, Outcome::Rejected) => false,
            (Expect::Keep | Expect::Reject, _) => true,
            _ => false,
        }
    }
}

pub struct Row {
    pub label: String,
    pub cells: Vec<Cell>,
}

pub struct Table {
    pub mode: Mode,
    pub topology: Topology,
    pub rows: Vec<Row>,
}

fn run_one(
    dataset: &SnvDataset,
    family: &Family,
    mode: Mode,
    topology: Topology,
    flags: Flags,
    expected_kept: usize
) -> Outcome {
    let mut settings = minimal_settings(family.index);
    let complex = &mut settings.complex_filter_parameter;
    complex.mode_of_inheritance = match mode {
        Mode::Dom => ModeOfInheritance::Dom,
        Mode::Rec => ModeOfInheritance::Rec,
        Mode::CompHet => ModeOfInheritance::CompHet,
    };
    complex.paternal_uuid = topology.has_father().then_some(family.father);
    complex.maternal_uuid = topology.has_mother().then_some(family.mother);
    complex.check_for_denovo = flags.denovo;
    complex.paternal_disease_known = flags.paternal_known;
    complex.maternal_disease_known = flags.maternal_known;
    match run_filter(dataset, &VariantFilter::Domain::SnvLookups::build(dataset), &settings) {
        Ok(result) if result.kept_variant_count == expected_kept => Outcome::Kept,
        Ok(result) if result.kept_variant_count == 0 => Outcome::Rejected,
        Ok(result) => Outcome::Error(format!("unexpected kept count {}", result.kept_variant_count)),
        Err(error) => Outcome::Error(error.to_string()),
    }
}

/// Zygosity a parent has in the dataset: unselected parents are set to `Wt` so that rows that
/// differ only in an unused parent collapse into one.
fn project(selected: bool, z: Z) -> Option<Z> {
    selected.then_some(z)
}

fn label_of(z: Option<Z>) -> &'static str {
    z.map_or("*", Z::label)
}

fn single_table(mode: Mode, topology: Topology) -> Table {
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for index in Z::ALL {
        for father in Z::ALL {
            for mother in Z::ALL {
                let father_p = project(topology.has_father(), father);
                let mother_p = project(topology.has_mother(), mother);
                let label = format!(
                    "{} · {} · {}",
                    index.label(),
                    label_of(father_p),
                    label_of(mother_p)
                );
                let Some((dataset, family)) = build_single(
                    index,
                    father_p.unwrap_or(Z::Wt),
                    mother_p.unwrap_or(Z::Wt)
                ) else {
                    continue;
                };
                if !seen.insert(label.clone()) {
                    continue;
                }
                let cells = Flags::all()
                    .into_iter()
                    .map(|flags| Cell {
                        flags,
                        outcome: run_one(&dataset, &family, mode, topology, flags, 1),
                        expect: oracle::single(
                            mode,
                            topology,
                            flags,
                            index,
                            father_p.unwrap_or(Z::Wt),
                            mother_p.unwrap_or(Z::Wt)
                        ),
                    })
                    .collect();
                rows.push(Row { label, cells });
            }
        }
    }
    Table { mode, topology, rows }
}

fn pair_table(topology: Topology) -> Table {
    let mut components = Vec::new();
    for father in Z::ALL {
        for mother in Z::ALL {
            components.push((father, mother));
        }
    }
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for (i, &a) in components.iter().enumerate() {
        for &b in &components[i..] {
            let project_component = |c: (Z, Z)| (
                project(topology.has_father(), c.0),
                project(topology.has_mother(), c.1),
            );
            let (pa, pb) = (project_component(a), project_component(b));
            let text = |c: (Option<Z>, Option<Z>)| format!("({},{})", label_of(c.0), label_of(c.1));
            // unordered pair: A and B are interchangeable
            let (first, second) = {
                let (x, y) = (text(pa), text(pb));
                if x <= y { (x, y) } else { (y, x) }
            };
            let label = format!("A{first} + B{second}");
            if !seen.insert(label.clone()) {
                continue;
            }
            let unwrap = |c: (Option<Z>, Option<Z>)| (c.0.unwrap_or(Z::Wt), c.1.unwrap_or(Z::Wt));
            let (dataset, family) = build_pair(unwrap(pa), unwrap(pb));
            let cells = Flags::all()
                .into_iter()
                .map(|flags| Cell {
                    flags,
                    outcome: run_one(&dataset, &family, Mode::CompHet, topology, flags, 2),
                    expect: oracle::pair(topology, flags, unwrap(pa), unwrap(pb)),
                })
                .collect();
            rows.push(Row { label, cells });
        }
    }
    Table { mode: Mode::CompHet, topology, rows }
}

pub fn run(modes: &[Mode], topologies: &[Topology]) -> Vec<Table> {
    let mut tables = Vec::new();
    for &mode in modes {
        for &topology in topologies {
            tables.push(match mode {
                Mode::CompHet => pair_table(topology),
                _ => single_table(mode, topology),
            });
        }
    }
    tables
}
