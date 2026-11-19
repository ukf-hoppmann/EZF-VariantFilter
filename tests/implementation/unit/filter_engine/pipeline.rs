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

        let expected = run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings).expect("filter should succeed");
        for block_size in [1, 3, 7, 4096] {
            let result = run_filter_with(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings, &FilterTuning { block_size, ..FilterTuning::DEFAULT })
                .expect("filter should succeed");
            assert_eq!(result, expected, "{mode:?}, block size {block_size}");
        }
    }
}

mod ordered_ids {
    use super::*;
    use uuid::Uuid;
    use VariantFilter::Domain::SnvDataset;

    /// The index carries variants on several chromosomes, added in a scrambled order.
    fn scrambled_dataset() -> (SnvDataset, Uuid) {
        let mut builder = FixtureBuilder::default();
        let (index_id, analysis_id) = builder.add_patient_with_analysis();
        for (chromosome, position) in [
            (Chromosome::Two, 5),
            (Chromosome::X, 1),
            (Chromosome::One, 100),
            (Chromosome::TwentyTwo, 7),
            (Chromosome::One, 50),
            (Chromosome::Ten, 3),
        ] {
            let variant_id = builder.add_variant(chromosome, position, "A", "G");
            builder.add_occurrence(variant_id, analysis_id, "het", &[]);
        }
        (builder.build(), index_id)
    }

    fn positions_of(dataset: &SnvDataset, occurrence_ids: &[Uuid]) -> Vec<(Chromosome, i64)> {
        occurrence_ids
            .iter()
            .map(|occurrence_id| {
                let occurrence = &dataset.raw_data.analysis_specific_variants[occurrence_id];
                let variant = dataset.raw_data.simple_variants
                    .values()
                    .find(|variant| variant.variant_id == occurrence.variant_id)
                    .expect("simple variant");
                (variant.chromosome, variant.start_position)
            })
            .collect()
    }

    #[test]
    fn the_ids_are_ordered_by_chromosome_then_position() {
        let (dataset, index_id) = scrambled_dataset();
        let settings = minimal_settings(index_id);
        let result = run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings).expect("filter should succeed");

        assert_eq!(result.kept_variant_count, 6);
        assert_eq!(result.occurrence_ids.len(), 6);
        assert_eq!(
            positions_of(&dataset, &result.occurrence_ids),
            vec![
                (Chromosome::One, 50),
                (Chromosome::One, 100),
                (Chromosome::Two, 5),
                (Chromosome::Ten, 3),
                (Chromosome::TwentyTwo, 7),
                (Chromosome::X, 1)
            ]
        );
    }

    #[test]
    fn the_order_is_the_same_for_every_run_and_block_size() {
        let (dataset, index_id) = scrambled_dataset();
        let settings = minimal_settings(index_id);
        let expected = run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings).expect("filter").occurrence_ids;
        for block_size in [1, 2, 4096] {
            for _ in 0..3 {
                let result = run_filter_with(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings, &FilterTuning { block_size, ..FilterTuning::DEFAULT })
                    .expect("filter");
                assert_eq!(result.occurrence_ids, expected, "block size {block_size}");
            }
        }
    }

    #[test]
    fn variants_at_the_same_position_are_ordered_by_occurrence_id() {
        let mut builder = FixtureBuilder::default();
        let (index_id, analysis_id) = builder.add_patient_with_analysis();
        let first = builder.add_variant(Chromosome::One, 10, "A", "G");
        let second = builder.add_variant(Chromosome::One, 10, "A", "T");
        let occurrence_second = builder.add_occurrence(second, analysis_id, "het", &[]);
        let occurrence_first = builder.add_occurrence(first, analysis_id, "het", &[]);
        let dataset = builder.build();

        let result = run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &minimal_settings(index_id)).expect("filter");
        let mut expected = vec![occurrence_first, occurrence_second];
        expected.sort();
        assert_eq!(result.occurrence_ids, expected);
    }
}

mod threads {
    use super::*;
    use crate::trio_generator::{ TrioParameters, generate_trio };
    use VariantFilter::Domain::{ SnvDataset, SnvLookups };

    #[test]
    fn the_result_does_not_depend_on_the_thread_count_on_trio_data() {
        let generated = generate_trio(TrioParameters::new(1500));
        let (index, father, mother) = (generated.index, generated.father, generated.mother);
        let dataset = SnvDataset::try_from_raw_data(generated.raw).expect("generated dataset is valid");
        let lookups = SnvLookups::build(&dataset);

        for mode in [ModeOfInheritance::Dom, ModeOfInheritance::Rec, ModeOfInheritance::CompHet] {
            let mut settings = minimal_settings(index);
            settings.complex_filter_parameter.paternal_uuid = Some(father);
            settings.complex_filter_parameter.maternal_uuid = Some(mother);
            settings.complex_filter_parameter.mode_of_inheritance = mode;
            settings.simple_filter_parameter.is_read_depth_filter = true;
            settings.simple_filter_parameter.min_read_depth = Some(10);

            let expected = run_filter(&dataset, &lookups, &settings).expect("filter should succeed");
            println!("{mode:?}: {} variants kept", expected.kept_variant_count);
            if mode == ModeOfInheritance::Dom {
                assert!(expected.kept_variant_count > 0, "the comparison would prove nothing");
            }
            for (block_size, threads) in [(64, 2), (64, 4), (1000, 3), (4096, 8), (7, 16)] {
                let tuning = FilterTuning { block_size, threads };
                let result = run_filter_with(&dataset, &lookups, &settings, &tuning).expect(
                    "filter should succeed"
                );
                assert_eq!(result, expected, "{mode:?}, block size {block_size}, threads {threads}");
            }
        }
    }
}
