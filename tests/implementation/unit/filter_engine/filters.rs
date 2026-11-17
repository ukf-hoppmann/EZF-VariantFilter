//! The individual per-variant filters, each on one variant with chosen annotations.
use crate::common::FixtureBuilder;
use VariantFilter::{
    Application::filter_engine::{
        CustomColumnFilter,
        ImpactFilter,
        LookupGeneFilter,
        PanelGeneFilter,
        PreparedDataset,
        ReadDepthFilter,
        VariantFilter as VariantFilterTrait,
    },
    Domain::{
        Chromosome,
        ImpactSeverity,
        SnvFilter::{ CustomFilter, CustomFilterDataType, CustomFilterOperator, CustomFilterValue },
    },
};

/// Builds one index variant with the given annotations and asks `filter` about it.
fn keeps(filter: &dyn VariantFilterTrait, annotations: &[(&str, &str)]) -> bool {
    let mut builder = FixtureBuilder::default();
    let (index_id, analysis_id) = builder.add_patient_with_analysis();
    let variant_id = builder.add_variant(Chromosome::Seven, 100, "A", "G");
    builder.add_occurrence(variant_id, analysis_id, "het", annotations);
    let dataset = builder.build();
    let prepared = PreparedDataset::new(&dataset);
    let ctx = prepared.context(index_id);
    let candidate = prepared
        .index_candidates(&index_id)
        .next()
        .expect("the fixture has one index variant");
    filter.keep(&ctx, &candidate)
}

mod read_depth {
    use super::*;

    #[test]
    fn a_depth_below_the_minimum_is_rejected() {
        let filter = ReadDepthFilter::new(20);
        assert!(!keeps(&filter, &[("t_ref_count", "5"), ("t_alt_count", "5")]));
    }

    #[test]
    fn a_depth_at_the_minimum_is_kept() {
        let filter = ReadDepthFilter::new(20);
        assert!(keeps(&filter, &[("t_ref_count", "10"), ("t_alt_count", "10")]));
    }

    #[test]
    fn the_smaller_of_tumor_and_normal_depth_decides() {
        let filter = ReadDepthFilter::new(20);
        let annotations = [
            ("t_ref_count", "50"),
            ("t_alt_count", "50"),
            ("n_ref_count", "5"),
            ("n_alt_count", "5"),
        ];
        assert!(!keeps(&filter, &annotations));
    }

    #[test]
    fn a_variant_without_a_derivable_depth_is_kept() {
        assert!(keeps(&ReadDepthFilter::new(20), &[]));
    }
}

mod genes {
    use super::*;

    #[test]
    fn the_panel_filter_keeps_a_variant_in_a_selected_gene_ignoring_case() {
        let filter = PanelGeneFilter::new(vec!["brca1".into()]);
        assert!(keeps(&filter, &[("hugo_symbol", "BRCA1")]));
    }

    #[test]
    fn the_panel_filter_rejects_a_variant_outside_the_selected_genes() {
        let filter = PanelGeneFilter::new(vec!["BRCA1".into()]);
        assert!(!keeps(&filter, &[("hugo_symbol", "TP53")]));
    }

    #[test]
    fn the_panel_filter_rejects_a_variant_without_a_gene() {
        assert!(!keeps(&PanelGeneFilter::new(vec!["BRCA1".into()]), &[]));
    }

    #[test]
    fn the_lookup_filter_works_like_the_panel_filter_on_its_own_gene_set() {
        let filter = LookupGeneFilter::new(vec!["TP53".into()]);
        assert!(keeps(&filter, &[("hugo_symbol", "TP53")]));
        assert!(!keeps(&filter, &[("hugo_symbol", "BRCA1")]));
    }
}

mod impact {
    use super::*;

    #[test]
    fn a_matching_severity_is_kept() {
        let filter = ImpactFilter::new(vec![ImpactSeverity::High]);
        assert!(keeps(&filter, &[("sequence_ontology", "stop_gained")]));
    }

    #[test]
    fn a_different_severity_is_rejected() {
        let filter = ImpactFilter::new(vec![ImpactSeverity::High]);
        assert!(!keeps(&filter, &[("sequence_ontology", "synonymous_variant")]));
    }

    #[test]
    fn a_variant_without_a_recognizable_consequence_is_rejected() {
        let filter = ImpactFilter::new(vec![ImpactSeverity::High]);
        assert!(!keeps(&filter, &[]));
        assert!(!keeps(&filter, &[("sequence_ontology", "unknown_term")]));
    }

    #[test]
    fn the_highest_of_several_consequences_decides() {
        let filter = ImpactFilter::new(vec![ImpactSeverity::Med]);
        let annotations = [
            ("sequence_ontology", "synonymous_variant"),
            ("sequence_ontology", "missense_variant"),
        ];
        assert!(keeps(&filter, &annotations));
    }
}

mod custom_column {
    use super::*;

    fn integer_filter(operator: CustomFilterOperator, values: Vec<i64>) -> CustomColumnFilter {
        CustomColumnFilter::new(CustomFilter {
            filter_column: "score".into(),
            data_type: CustomFilterDataType::Integer,
            operator,
            values: values.into_iter().map(CustomFilterValue::Integer).collect(),
        })
    }

    #[test]
    fn a_matching_value_is_kept() {
        let filter = integer_filter(CustomFilterOperator::GreaterOrEqual, vec![10]);
        assert!(keeps(&filter, &[("score", "10")]));
    }

    #[test]
    fn a_non_matching_value_is_rejected() {
        let filter = integer_filter(CustomFilterOperator::GreaterThan, vec![10]);
        assert!(!keeps(&filter, &[("score", "10")]));
    }

    #[test]
    fn a_missing_column_does_not_satisfy_the_comparison() {
        let filter = integer_filter(CustomFilterOperator::Equals, vec![1]);
        assert!(!keeps(&filter, &[]));
    }

    #[test]
    fn a_value_that_cannot_be_parsed_does_not_match() {
        let filter = integer_filter(CustomFilterOperator::Equals, vec![1]);
        assert!(!keeps(&filter, &[("score", "abc")]));
    }

    #[test]
    fn strings_are_compared_ignoring_case() {
        let filter = CustomColumnFilter::new(CustomFilter {
            filter_column: "caller".into(),
            data_type: CustomFilterDataType::String,
            operator: CustomFilterOperator::Equals,
            values: vec![CustomFilterValue::String("Mutect2".into())],
        });
        assert!(keeps(&filter, &[("caller", "mutect2")]));
    }
}
