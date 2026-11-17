//! `FilterFactory`: which filters a `FilterSettings` payload creates.
use crate::common::minimal_settings;
use uuid::Uuid;
use VariantFilter::{
    Application::filter_engine::{ Evaluation, FilterFactory, IFilter, complexity },
    Domain::{
        ImpactSeverity,
        SnvFilter::{
            CustomFilter,
            CustomFilterDataType,
            CustomFilterOperator,
            CustomFilterValue,
            FilterSettings,
            ModeOfInheritance,
        },
    },
};

fn complexities(settings: &FilterSettings) -> Vec<u32> {
    let mut values: Vec<u32> = FilterFactory::from_settings(settings)
        .iter()
        .map(|filter| filter.complexity())
        .collect();
    values.sort_unstable();
    values
}

fn custom_filter(column: &str) -> CustomFilter {
    CustomFilter {
        filter_column: column.into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Equals,
        values: vec![CustomFilterValue::Integer(1)],
    }
}

#[test]
fn a_payload_without_active_filters_creates_only_the_moi_filter() {
    let settings = minimal_settings(Uuid::nil());
    assert_eq!(complexities(&settings), vec![complexity::MOI]);
}

#[test]
fn every_active_filter_is_created() {
    let mut settings = minimal_settings(Uuid::nil());
    let simple = &mut settings.simple_filter_parameter;
    simple.is_panel_filter = true;
    simple.panel_gene_set = vec!["BRCA1".into()];
    simple.is_lookup_filter = true;
    simple.lookup_gene_set = vec!["TP53".into()];
    simple.is_read_depth_filter = true;
    simple.min_read_depth = Some(20);
    simple.is_impact_filter = true;
    simple.impact_set = vec![ImpactSeverity::High];
    settings.custom_filters = vec![custom_filter("a"), custom_filter("b")];

    assert_eq!(
        complexities(&settings),
        vec![
            complexity::READ_DEPTH,
            complexity::PANEL_GENES,
            complexity::LOOKUP_GENES,
            complexity::IMPACT,
            complexity::CUSTOM_COLUMN,
            complexity::CUSTOM_COLUMN,
            complexity::MOI
        ]
    );
}

#[test]
fn values_of_an_inactive_filter_create_nothing() {
    let mut settings = minimal_settings(Uuid::nil());
    let simple = &mut settings.simple_filter_parameter;
    simple.panel_gene_set = vec!["BRCA1".into()];
    simple.lookup_gene_set = vec!["TP53".into()];
    simple.min_read_depth = Some(20);
    simple.impact_set = vec![ImpactSeverity::High];
    assert_eq!(complexities(&settings), vec![complexity::MOI]);
}

#[test]
fn an_active_read_depth_or_impact_filter_without_a_value_creates_nothing() {
    let mut settings = minimal_settings(Uuid::nil());
    settings.simple_filter_parameter.is_read_depth_filter = true;
    settings.simple_filter_parameter.min_read_depth = None;
    settings.simple_filter_parameter.is_impact_filter = true;
    settings.simple_filter_parameter.impact_set = vec![];
    assert_eq!(complexities(&settings), vec![complexity::MOI]);
}

#[test]
fn the_inheritance_mode_decides_the_kind_of_the_moi_filter() {
    for (mode, whole_set) in [
        (ModeOfInheritance::Dom, false),
        (ModeOfInheritance::Rec, false),
        (ModeOfInheritance::CompHet, true),
    ] {
        let mut settings = minimal_settings(Uuid::nil());
        settings.complex_filter_parameter.mode_of_inheritance = mode;
        let filters: Vec<Box<dyn IFilter>> = FilterFactory::from_settings(&settings);
        assert_eq!(filters.len(), 1);
        assert_eq!(matches!(filters[0].evaluation(), Evaluation::WholeSet(_)), whole_set, "{mode:?}");
    }
}

#[test]
fn the_moi_filter_has_a_higher_complexity_than_every_other_filter() {
    let mut settings = minimal_settings(Uuid::nil());
    settings.simple_filter_parameter.is_read_depth_filter = true;
    settings.simple_filter_parameter.min_read_depth = Some(1);
    settings.custom_filters = vec![custom_filter("a")];
    let values = complexities(&settings);
    let (last, others) = values.split_last().expect("at least the MOI filter");
    assert_eq!(*last, complexity::MOI);
    assert!(others.iter().all(|value| value < last));
}

#[test]
fn the_needs_of_a_filter_list_are_the_union_of_what_its_filters_declare() {
    use VariantFilter::Application::{ filter_engine::FilterMain, filter_tuning::FilterTuning };

    let father = Uuid::from_u128(7);
    let mut settings = minimal_settings(Uuid::nil());
    settings.complex_filter_parameter.paternal_uuid = Some(father);
    settings.simple_filter_parameter.is_panel_filter = true;
    settings.simple_filter_parameter.panel_gene_set = vec!["BRCA1".into()];
    settings.custom_filters = vec![custom_filter("score")];

    let main = FilterMain::new(FilterFactory::from_settings(&settings), &FilterTuning::DEFAULT);
    let needs = main.needs();
    let names: Vec<&str> = needs.annotations.iter().map(String::as_str).collect();
    assert_eq!(names, vec!["hugo_symbol", "score", "zygosity"]);
    assert_eq!(needs.patients.iter().copied().collect::<Vec<_>>(), vec![father]);
}

#[test]
fn a_payload_without_filters_and_parents_needs_only_what_the_moi_filter_reads() {
    use VariantFilter::Application::{ filter_engine::FilterMain, filter_tuning::FilterTuning };

    let settings = minimal_settings(Uuid::nil());
    let main = FilterMain::new(FilterFactory::from_settings(&settings), &FilterTuning::DEFAULT);
    let needs = main.needs();
    assert_eq!(needs.annotations.len(), 2);
    assert!(needs.patients.is_empty());
}
