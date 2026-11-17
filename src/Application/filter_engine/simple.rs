use crate::Domain::{
    Annotation::ImpactSeverity,
    Derived::{ resolve_impact_severity, resolve_read_depth },
};
use super::{
    comparators::{ NumberOp, any_in_text, compare_number, is_one_of },
    filter::{ Candidate, Evaluation, FilterContext, IFilter, VariantFilter, complexity },
};

/// Keeps a candidate whose read depth is at least `min_depth`. A candidate without a derivable
/// depth is kept: missing evidence must never exclude a variant.
pub struct ReadDepthFilter {
    min_depth: i64,
}

impl ReadDepthFilter {
    pub fn new(min_depth: i64) -> Self {
        Self { min_depth }
    }
}

impl VariantFilter for ReadDepthFilter {
    fn keep(&self, _ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        let depth = resolve_read_depth(
            candidate.integer("t_ref_count"),
            candidate.integer("t_alt_count"),
            candidate.integer("n_ref_count"),
            candidate.integer("n_alt_count")
        );
        depth.is_none_or(|depth| compare_number(depth, &NumberOp::Ge(self.min_depth)))
    }
}

impl IFilter for ReadDepthFilter {
    fn complexity(&self) -> u32 {
        complexity::READ_DEPTH
    }

    fn required_annotations(&self) -> Vec<&str> {
        vec!["t_ref_count", "t_alt_count", "n_ref_count", "n_alt_count"]
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }
}

/// Keeps a candidate with at least one gene in the panel gene set (ignoring case).
pub struct PanelGeneFilter {
    genes: Vec<String>,
}

impl PanelGeneFilter {
    pub fn new(genes: Vec<String>) -> Self {
        Self { genes }
    }
}

impl VariantFilter for PanelGeneFilter {
    fn keep(&self, _ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        any_in_text(candidate.genes(), &self.genes)
    }
}

impl IFilter for PanelGeneFilter {
    fn complexity(&self) -> u32 {
        complexity::PANEL_GENES
    }

    fn required_annotations(&self) -> Vec<&str> {
        vec!["hugo_symbol"]
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }
}

/// Keeps a candidate with at least one gene in the lookup gene set (ignoring case).
pub struct LookupGeneFilter {
    genes: Vec<String>,
}

impl LookupGeneFilter {
    pub fn new(genes: Vec<String>) -> Self {
        Self { genes }
    }
}

impl VariantFilter for LookupGeneFilter {
    fn keep(&self, _ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        any_in_text(candidate.genes(), &self.genes)
    }
}

impl IFilter for LookupGeneFilter {
    fn complexity(&self) -> u32 {
        complexity::LOOKUP_GENES
    }

    fn required_annotations(&self) -> Vec<&str> {
        vec!["hugo_symbol"]
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }
}

/// Keeps a candidate whose impact severity is in the selected set. A candidate without a
/// recognizable consequence cannot satisfy the filter.
pub struct ImpactFilter {
    impact_set: Vec<ImpactSeverity>,
}

impl ImpactFilter {
    pub fn new(impact_set: Vec<ImpactSeverity>) -> Self {
        Self { impact_set }
    }
}

impl VariantFilter for ImpactFilter {
    fn keep(&self, _ctx: &FilterContext<'_>, candidate: &Candidate<'_>) -> bool {
        resolve_impact_severity(candidate.sequence_ontology_terms()).is_some_and(|severity|
            is_one_of(&severity, &self.impact_set)
        )
    }
}

impl IFilter for ImpactFilter {
    fn complexity(&self) -> u32 {
        complexity::IMPACT
    }

    fn required_annotations(&self) -> Vec<&str> {
        vec!["sequence_ontology"]
    }

    fn evaluation(&self) -> Evaluation<'_> {
        Evaluation::PerVariant(self)
    }
}
