//! The MOI filters: `MoiVariantFilter` (DOM/REC, decides one candidate) and `CompHetFilter`
//! (needs the whole candidate set).
use crate::common::{ FixtureBuilder, minimal_settings };
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::{
        Candidate,
        CompHetFilter,
        Evaluation,
        FilterNeeds,
        IFilter,
        MoiVariantFilter,
        PreparedDataset,
        VariantFilter as VariantFilterTrait,
        complexity,
    },
    Domain::{ Chromosome, SnvDataset, SnvFilter::ComplexFilterParameter },
};

fn params(father: Option<Uuid>, check_for_denovo: bool, stringent: bool) -> ComplexFilterParameter {
    let mut settings = minimal_settings(Uuid::nil());
    settings.complex_filter_parameter.paternal_uuid = father;
    settings.complex_filter_parameter.check_for_denovo = check_for_denovo;
    settings.complex_filter_parameter.stringent = stringent;
    settings.complex_filter_parameter
}

/// One index variant (`index_zygosity`) and optionally a father who also carries it.
fn family(index_zygosity: &str, father_zygosity: Option<&str>, gene: &str) -> (SnvDataset, Uuid, Uuid) {
    let mut builder = FixtureBuilder::default();
    let (index_id, index_analysis) = builder.add_patient_with_analysis();
    let (father_id, father_analysis) = builder.add_patient_with_analysis();
    let variant_id = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_occurrence(variant_id, index_analysis, index_zygosity, &[("hugo_symbol", gene)]);
    if let Some(zygosity) = father_zygosity {
        builder.add_occurrence(variant_id, father_analysis, zygosity, &[]);
    }
    (builder.build(), index_id, father_id)
}

fn keeps(filter: &MoiVariantFilter, dataset: &SnvDataset, index_id: Uuid) -> bool {
    let needs = FilterNeeds::of([filter as &dyn IFilter]);
    let lookups = VariantFilter::Domain::SnvLookups::build(dataset);
    let prepared = PreparedDataset::new(dataset, &lookups, index_id, &needs);
    let ctx = prepared.context();
    let candidate = prepared.index_candidates().next().expect("one index variant");
    filter.keep(&ctx, &candidate)
}

#[test]
fn dom_index_only_keeps_a_heterozygous_variant_and_rejects_a_homozygous_one() {
    let filter = MoiVariantFilter::dom(&params(None, false, false));
    let (het, index_id, _) = family("het", None, "BRCA1");
    let (hom, hom_index_id, _) = family("hom", None, "BRCA1");
    assert!(keeps(&filter, &het, index_id));
    assert!(!keeps(&filter, &hom, hom_index_id));
}

#[test]
fn rec_index_only_keeps_a_homozygous_variant_and_rejects_a_heterozygous_one() {
    let filter = MoiVariantFilter::rec(&params(None, false, false));
    let (hom, index_id, _) = family("hom", None, "BRCA1");
    let (het, het_index_id, _) = family("het", None, "BRCA1");
    assert!(keeps(&filter, &hom, index_id));
    assert!(!keeps(&filter, &het, het_index_id));
}

#[test]
fn dom_duo_keeps_a_variant_inherited_from_the_father() {
    let (dataset, index_id, father_id) = family("het", Some("het"), "BRCA1");
    let filter = MoiVariantFilter::dom(&params(Some(father_id), false, false));
    assert!(keeps(&filter, &dataset, index_id));
}

#[test]
fn dom_duo_gates_a_de_novo_variant_by_the_flag() {
    let (dataset, index_id, father_id) = family("het", None, "BRCA1");
    let without = MoiVariantFilter::dom(&params(Some(father_id), false, false));
    let with = MoiVariantFilter::dom(&params(Some(father_id), true, false));
    assert!(!keeps(&without, &dataset, index_id));
    assert!(keeps(&with, &dataset, index_id));
}

#[test]
fn stringent_rejects_a_match_while_the_gene_moi_is_not_known() {
    let (dataset, index_id, _) = family("het", None, "BRCA1");
    let filter = MoiVariantFilter::dom(&params(None, false, true));
    assert!(!keeps(&filter, &dataset, index_id));
}

#[test]
fn the_moi_filters_run_after_every_other_filter() {
    let dom = MoiVariantFilter::dom(&params(None, false, false));
    let comp_het = CompHetFilter::new(&params(None, false, false));
    for complexity_value in [dom.complexity(), comp_het.complexity()] {
        assert_eq!(complexity_value, complexity::MOI);
        for other in [
            complexity::READ_DEPTH,
            complexity::PANEL_GENES,
            complexity::LOOKUP_GENES,
            complexity::IMPACT,
            complexity::CUSTOM_COLUMN,
        ] {
            assert!(other < complexity_value);
        }
    }
}

#[test]
fn comp_het_is_a_whole_set_filter_and_dom_is_a_per_variant_filter() {
    let dom = MoiVariantFilter::dom(&params(None, false, false));
    let comp_het = CompHetFilter::new(&params(None, false, false));
    assert!(matches!(dom.evaluation(), Evaluation::PerVariant(_)));
    assert!(matches!(comp_het.evaluation(), Evaluation::WholeSet(_)));
}

mod comp_het {
    use super::*;
    use VariantFilter::Application::filter_engine::SetFilter;

    /// Index with the given `(gene, zygosity)` variants at the positions 100, 200, ...
    fn index_with(variants: &[(&str, &str)]) -> (SnvDataset, Uuid) {
        let mut builder = FixtureBuilder::default();
        let (index_id, index_analysis) = builder.add_patient_with_analysis();
        for (number, (gene, zygosity)) in variants.iter().enumerate() {
            let variant_id = builder.add_variant(
                Chromosome::Seven,
                (number as i64 + 1) * 100,
                "A",
                "G"
            );
            builder.add_occurrence(variant_id, index_analysis, zygosity, &[("hugo_symbol", gene)]);
        }
        (builder.build(), index_id)
    }

    fn kept_positions(dataset: &SnvDataset, index_id: Uuid) -> Vec<i64> {
        let filter = CompHetFilter::new(&params(None, false, false));
        let needs = FilterNeeds::of([&filter as &dyn IFilter]);
        let lookups = VariantFilter::Domain::SnvLookups::build(dataset);
        let prepared = PreparedDataset::new(dataset, &lookups, index_id, &needs);
        let ctx = prepared.context();
        let set: Vec<Candidate<'_>> = prepared.index_candidates().collect();
        let mut positions: Vec<i64> = filter
            .apply(&ctx, set)
            .iter()
            .map(|candidate| candidate.variant.start_position)
            .collect();
        positions.sort_unstable();
        positions
    }

    #[test]
    fn two_heterozygous_variants_in_one_gene_are_kept() {
        let (dataset, index_id) = index_with(&[("BRCA1", "het"), ("BRCA1", "het")]);
        assert_eq!(kept_positions(&dataset, index_id), vec![100, 200]);
    }

    #[test]
    fn variants_in_different_genes_are_dropped() {
        let (dataset, index_id) = index_with(&[("BRCA1", "het"), ("TP53", "het")]);
        assert!(kept_positions(&dataset, index_id).is_empty());
    }

    #[test]
    fn a_single_variant_and_a_homozygous_variant_do_not_form_a_pair() {
        let (dataset, index_id) = index_with(&[("BRCA1", "het"), ("BRCA1", "hom")]);
        assert!(kept_positions(&dataset, index_id).is_empty());
    }

    #[test]
    fn only_the_variants_of_a_matching_pair_survive() {
        let (dataset, index_id) = index_with(
            &[("BRCA1", "het"), ("BRCA1", "het"), ("TP53", "het")]
        );
        assert_eq!(kept_positions(&dataset, index_id), vec![100, 200]);
    }

    /// Which parent a duo has.
    #[derive(Clone, Copy)]
    enum Parent {
        Father,
        Mother,
    }

    /// An index with two heterozygous variants in BRCA1 (positions 100 and 200) and one parent
    /// who carries them as given (`None` = wild type). Returns the kept positions of a
    /// `CompHetFilter` for that duo; `known` sets the known-disease flag of that parent.
    fn duo_kept_positions(
        parent: Parent,
        carries: (Option<&str>, Option<&str>),
        known: bool,
        check_for_denovo: bool
    ) -> Vec<i64> {
        let mut builder = FixtureBuilder::default();
        let (index_id, index_analysis) = builder.add_patient_with_analysis();
        let (parent_id, parent_analysis) = builder.add_patient_with_analysis();
        for (number, parent_zygosity) in [carries.0, carries.1].into_iter().enumerate() {
            let variant_id = builder.add_variant(
                Chromosome::Seven,
                (number as i64 + 1) * 100,
                "A",
                "G"
            );
            builder.add_occurrence(variant_id, index_analysis, "het", &[("hugo_symbol", "BRCA1")]);
            if let Some(zygosity) = parent_zygosity {
                builder.add_occurrence(variant_id, parent_analysis, zygosity, &[]);
            }
        }
        let dataset = builder.build();

        let mut settings = minimal_settings(Uuid::nil());
        let parameter = &mut settings.complex_filter_parameter;
        parameter.check_for_denovo = check_for_denovo;
        match parent {
            Parent::Father => {
                parameter.paternal_uuid = Some(parent_id);
                parameter.paternal_disease_known = known;
            }
            Parent::Mother => {
                parameter.maternal_uuid = Some(parent_id);
                parameter.maternal_disease_known = known;
            }
        }
        let filter = CompHetFilter::new(&settings.complex_filter_parameter);
        let needs = FilterNeeds::of([&filter as &dyn IFilter]);
        let lookups = VariantFilter::Domain::SnvLookups::build(&dataset);
        let prepared = PreparedDataset::new(&dataset, &lookups, index_id, &needs);
        let ctx = prepared.context();
        let set: Vec<Candidate<'_>> = prepared.index_candidates().collect();
        let mut positions: Vec<i64> = filter
            .apply(&ctx, set)
            .iter()
            .map(|candidate| candidate.variant.start_position)
            .collect();
        positions.sort_unstable();
        positions
    }

    const BOTH_PARENTS: [Parent; 2] = [Parent::Father, Parent::Mother];

    #[test]
    fn duo_known_disease_drops_a_pair_the_parent_carries_no_part_of() {
        for parent in BOTH_PARENTS {
            for check_for_denovo in [false, true] {
                assert!(duo_kept_positions(parent, (None, None), true, check_for_denovo).is_empty());
            }
        }
    }

    #[test]
    fn duo_without_the_known_flag_still_keeps_a_de_novo_pair_when_asked() {
        for parent in BOTH_PARENTS {
            assert_eq!(duo_kept_positions(parent, (None, None), false, true), vec![100, 200]);
            assert!(duo_kept_positions(parent, (None, None), false, false).is_empty());
        }
    }

    #[test]
    fn duo_known_disease_keeps_a_pair_the_parent_carries_one_part_of_only_as_de_novo_mix() {
        for parent in BOTH_PARENTS {
            for carried in [(Some("het"), None), (None, Some("hom"))] {
                assert_eq!(duo_kept_positions(parent, carried, true, true), vec![100, 200]);
                assert!(duo_kept_positions(parent, carried, true, false).is_empty());
            }
        }
    }

    #[test]
    fn duo_known_disease_keeps_a_pair_the_parent_carries_both_parts_of() {
        for parent in BOTH_PARENTS {
            for check_for_denovo in [false, true] {
                let kept = duo_kept_positions(
                    parent,
                    (Some("het"), Some("het")),
                    true,
                    check_for_denovo
                );
                assert_eq!(kept, vec![100, 200]);
            }
        }
    }

    #[test]
    fn duo_known_disease_drops_a_pair_with_an_undecided_part() {
        for parent in BOTH_PARENTS {
            assert!(duo_kept_positions(parent, (Some("het"), Some("unk")), true, true).is_empty());
        }
    }
}

#[test]
fn the_moi_filters_declare_zygosity_genes_and_their_parents() {
    let father = Uuid::from_u128(1);
    let mother = Uuid::from_u128(2);
    let mut settings = minimal_settings(Uuid::nil());
    settings.complex_filter_parameter.paternal_uuid = Some(father);
    settings.complex_filter_parameter.maternal_uuid = Some(mother);
    let parameter = settings.complex_filter_parameter;

    let dom = MoiVariantFilter::dom(&parameter);
    let comp_het = CompHetFilter::new(&parameter);
    for filter in [&dom as &dyn IFilter, &comp_het as &dyn IFilter] {
        let mut names = filter.required_annotations();
        names.sort_unstable();
        assert_eq!(names, vec!["hugo_symbol", "zygosity"]);
        assert_eq!(filter.required_patients(), vec![father, mother]);
    }
    assert!(MoiVariantFilter::dom(&params(None, false, false)).required_patients().is_empty());
}
