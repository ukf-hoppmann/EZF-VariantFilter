//! The expected result, written down from the tables in
//! `docs/development/interfaces/filter-contract.md` and NOT from the engine code, so the
//! comparison is an independent check.

use crate::genotypes::{ Topology, Z };

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mode {
    Dom,
    Rec,
    CompHet,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Dom, Mode::Rec, Mode::CompHet];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Dom => "DOM",
            Mode::Rec => "REC",
            Mode::CompHet => "COMP_HET",
        }
    }
}

/// The three boolean options of the complex filter that this matrix varies.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Flags {
    pub denovo: bool,
    pub paternal_known: bool,
    pub maternal_known: bool,
}

impl Flags {
    /// All 8 combinations, `denovo` varying slowest.
    pub fn all() -> Vec<Flags> {
        let mut flags = Vec::new();
        for bits in 0..8u8 {
            flags.push(Flags {
                denovo: bits & 4 != 0,
                paternal_known: bits & 2 != 0,
                maternal_known: bits & 1 != 0,
            });
        }
        flags
    }

    pub fn label(&self) -> String {
        let mut parts = Vec::new();
        if self.denovo {
            parts.push("dn");
        }
        if self.paternal_known {
            parts.push("V");
        }
        if self.maternal_known {
            parts.push("M");
        }
        if parts.is_empty() { "none".to_owned() } else { parts.join("+") }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Expect {
    Keep,
    Reject,
    /// The configuration is invalid per contract (a known-disease flag for an unselected
    /// parent, or both flags for DOM/REC). No expectation.
    Invalid,
    /// The contract leaves this case open. No expectation.
    Open,
}

pub fn config_valid(mode: Mode, topology: Topology, flags: Flags) -> bool {
    if flags.paternal_known && !topology.has_father() {
        return false;
    }
    if flags.maternal_known && !topology.has_mother() {
        return false;
    }
    !(mode != Mode::CompHet && flags.paternal_known && flags.maternal_known)
}

fn verdict(keep: bool) -> Expect {
    if keep { Expect::Keep } else { Expect::Reject }
}

/// DOM / REC with one variant.
pub fn single(mode: Mode, topology: Topology, flags: Flags, index: Z, father: Z, mother: Z) -> Expect {
    if !config_valid(mode, topology, flags) {
        return Expect::Invalid;
    }
    let dom = mode == Mode::Dom;
    if index != (if dom { Z::Het } else { Z::Hom }) {
        return Expect::Reject;
    }
    match topology {
        Topology::Index => Expect::Keep,
        Topology::DuoFather | Topology::DuoMother => {
            let (parent, known) = if topology == Topology::DuoFather {
                (father, flags.paternal_known)
            } else {
                (mother, flags.maternal_known)
            };
            verdict(match parent {
                Z::Wt => flags.denovo && !known,
                // a known-disease parent must be HET (DOM) / HOM (REC)
                Z::Het => !(known && !dom),
                Z::Hom => !(known && dom),
            })
        }
        Topology::Trio => match (flags.paternal_known, flags.maternal_known) {
            (false, false) => {
                if dom && father.carries() && mother.carries() {
                    return Expect::Open; // contract only states "exactly one carries"
                }
                let inherited = if dom {
                    father.carries() || mother.carries()
                } else {
                    father.carries() && mother.carries()
                };
                verdict(inherited || flags.denovo)
            }
            (paternal, _) => {
                let (affected, other) = if paternal { (father, mother) } else { (mother, father) };
                verdict(if dom {
                    affected == Z::Het && other == Z::Wt
                } else {
                    affected == Z::Hom && other != Z::Hom
                })
            }
        },
    }
}

/// COMP_HET with two heterozygous index variants; each component is `(father, mother)`.
pub fn pair(topology: Topology, flags: Flags, a: (Z, Z), b: (Z, Z)) -> Expect {
    if !config_valid(Mode::CompHet, topology, flags) {
        return Expect::Invalid;
    }
    match topology {
        Topology::Index => Expect::Keep,
        Topology::DuoFather | Topology::DuoMother => {
            let (pa, pb, known) = if topology == Topology::DuoFather {
                (a.0, b.0, flags.paternal_known)
            } else {
                (a.1, b.1, flags.maternal_known)
            };
            // a known-disease parent must supply at least one component
            if known && !(pa.carries() || pb.carries()) {
                return Expect::Reject;
            }
            verdict((pa.carries() && pb.carries()) || flags.denovo)
        }
        Topology::Trio => {
            let sourced = |c: (Z, Z)| c.0.carries() || c.1.carries();
            let father_only = |c: (Z, Z)| c.0.carries() && !c.1.carries();
            let mother_only = |c: (Z, Z)| c.1.carries() && !c.0.carries();
            let disease_ok = match (flags.paternal_known, flags.maternal_known) {
                (false, false) => true,
                (true, false) => father_only(a) || father_only(b),
                (false, true) => mother_only(a) || mother_only(b),
                (true, true) =>
                    (father_only(a) && mother_only(b)) || (father_only(b) && mother_only(a)),
            };
            verdict(disease_ok && ((sourced(a) && sourced(b)) || flags.denovo))
        }
    }
}
