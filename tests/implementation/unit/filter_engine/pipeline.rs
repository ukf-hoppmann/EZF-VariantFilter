//! `run_filter_with`: the tuning changes how the engine works, never what it returns.
use crate::common::{ FixtureBuilder, minimal_settings };
use VariantFilter::{
    Application::{
        filter_engine::{ run_filter, run_filter_with },
        filter_tuning::FilterTuning,
    },
    Domain::{ Chromosome, SnvFilter::ModeOfInheritance },
};

#[test]
fn the_result_does_not_depend_on_the_block_size() {
    let mut builder = FixtureBuilder::default();
    let (index_id, index_analysis) = builder.add_patient_with_analysis();
    for position in 1..=40 {
        let variant_id = builder.add_variant(Chromosome::Seven, position * 100, "A", "G");
        let gene = if position % 2 == 0 { "BRCA1" } else { "TP53" };
        builder.add_occurrence(variant_id, index_analysis, "het", &[("hugo_symbol", gene)]);
    }
    let dataset = builder.build();

    for mode in [ModeOfInheritance::Dom, ModeOfInheritance::Rec, ModeOfInheritance::CompHet] {
        let mut settings = minimal_settings(index_id);
        settings.complex_filter_parameter.mode_of_inheritance = mode;
        settings.simple_filter_parameter.is_panel_filter = true;
        settings.simple_filter_parameter.panel_gene_set = vec!["BRCA1".into()];

        let expected = run_filter(&dataset, &settings).expect("filter should succeed");
        for block_size in [1, 3, 7, 4096] {
            let result = run_filter_with(&dataset, &settings, &FilterTuning { block_size })
                .expect("filter should succeed");
            assert_eq!(result, expected, "{mode:?}, block size {block_size}");
        }
    }
}
