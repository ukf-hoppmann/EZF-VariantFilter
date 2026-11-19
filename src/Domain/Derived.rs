/// Loading-time-derived simple-filter values (`TASK-009`), isolated behind resolver
/// functions so a later native column can replace them without changing filter evaluation (see
/// "Derived simple-filter values" in `docs/development/interfaces/filter-contract.md`).

use super::Annotation::ImpactSeverity;

/// Rank used to pick the most severe consequence; higher is more severe. The enum itself has no
/// ordering because its declaration order is part of the published wire schema.
fn severity_rank(severity: ImpactSeverity) -> u8 {
    match severity {
        ImpactSeverity::Modifier => 0,
        ImpactSeverity::Low => 1,
        ImpactSeverity::Med => 2,
        ImpactSeverity::High => 3,
    }
}

/// Maps one `sequence_ontology` consequence term onto its severity. This function is the single
/// source of the mapping (the interface doc refers here). Unknown terms resolve to `None`.
pub fn sequence_ontology_severity(term: &str) -> Option<ImpactSeverity> {
    match term {
        | "splice_acceptor_variant"
        | "splice_donor_variant"
        | "stop_gained"
        | "stop_lost"
        | "frameshift_variant"
        | "start_lost"
        | "exon_loss_variant"
        | "transcript_ablation"
        | "chromosome_number_variation"
        | "rare_amino_acid_variant" => Some(ImpactSeverity::High),
        | "missense_variant"
        | "inframe_insertion"
        | "inframe_deletion"
        | "disruptive_inframe_insertion"
        | "disruptive_inframe_deletion"
        | "conservative_inframe_insertion"
        | "conservative_inframe_deletion"
        | "regulatory_region_ablation" => Some(ImpactSeverity::Med),
        | "initiator_codon_variant"
        | "splice_region_variant"
        | "synonymous_variant"
        | "stop_retained_variant" => Some(ImpactSeverity::Low),
        | "coding_sequence_variant"
        | "intron_variant"
        | "intergenic_variant"
        | "downstream_gene_variant"
        | "upstream_gene_variant"
        | "5_prime_UTR_variant"
        | "3_prime_UTR_variant"
        | "regulatory_region_variant"
        | "TF_binding_site_variant"
        | "mature_miRNA_variant"
        | "nc_transcript_variant"
        | "NMD_transcript_variant"
        | "non_coding_exon_variant"
        | "incomplete_terminal_codon_variant"
        | "transcript_amplification"
        | "feature_elongation"
        | "feature_truncation" => Some(ImpactSeverity::Modifier),
        _ => None,
    }
}

/// If a variant has several consequences, the highest known severity wins. Returns `None` when
/// no consequence term is known.
pub fn resolve_impact_severity<'a>(
    sequence_ontology_terms: impl Iterator<Item = &'a str>
) -> Option<ImpactSeverity> {
    sequence_ontology_terms.filter_map(sequence_ontology_severity).max_by_key(|severity| severity_rank(*severity))
}

/// Tumor depth is `t_ref_count + t_alt_count`, normal depth is `n_ref_count + n_alt_count`.
/// When both depths are known, the smaller decides. When only one is known, that one is used.
/// `None` means neither can be derived — missing evidence must never exclude a variant, so the
/// caller must treat `None` as "no constraint", not as a failing comparison.
pub fn resolve_read_depth(
    tumor_ref_count: Option<i64>,
    tumor_alt_count: Option<i64>,
    normal_ref_count: Option<i64>,
    normal_alt_count: Option<i64>
) -> Option<i64> {
    let tumor_depth = match (tumor_ref_count, tumor_alt_count) {
        (Some(reference), Some(alt)) => Some(reference + alt),
        _ => None,
    };
    let normal_depth = match (normal_ref_count, normal_alt_count) {
        (Some(reference), Some(alt)) => Some(reference + alt),
        _ => None,
    };
    match (tumor_depth, normal_depth) {
        (Some(tumor), Some(normal)) => Some(tumor.min(normal)),
        (Some(tumor), None) => Some(tumor),
        (None, Some(normal)) => Some(normal),
        (None, None) => None,
    }
}
