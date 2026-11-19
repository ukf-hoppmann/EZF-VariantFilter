//! `validate_filter_settings`: structural validation of `FilterSettings`.
use VariantFilter::Application::filter_settings::*;
use std::collections::BTreeSet;
use VariantFilter::Domain::FilterSettingsError;
use VariantFilter::Domain::SnvFilter::*;

use uuid::Uuid;

fn base_settings() -> FilterSettings {
    FilterSettings {
        index_uuid: Uuid::new_v4(),
        simple_filter_parameter: SimpleFilterParameter {
            is_cnv_change_filter: false,
            min_cnv_gain: None,
            min_cnv_loss: None,
            is_panel_filter: false,
            panel_gene_set: vec![],
            is_lookup_filter: false,
            lookup_gene_set: vec![],
            is_read_depth_filter: false,
            min_read_depth: None,
            is_gnomad_filter: false,
            max_frequency: None,
            is_impact_filter: false,
            impact_set: vec![],
        },
        complex_filter_parameter: ComplexFilterParameter {
            paternal_uuid: None,
            maternal_uuid: None,
            mode_of_inheritance: ModeOfInheritance::Dom,
            check_for_denovo: false,
            paternal_disease_known: false,
            maternal_disease_known: false,
            stringent: false,
            include_cnvs: false,
        },
        custom_filters: vec![],
    }
}

fn known_columns() -> BTreeSet<String> {
    BTreeSet::from(["read_depth".to_string(), "is_hotspot".to_string()])
}

#[test]
fn accepts_minimal_settings() {
    assert_eq!(validate_filter_settings(&base_settings(), &known_columns()), Ok(()));
}

#[test]
fn rejects_max_frequency_above_range() {
    let mut settings = base_settings();
    settings.simple_filter_parameter.max_frequency = Some(1.5);
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::MaxFrequencyOutOfRange { value: 1.5 })
    );
}

#[test]
fn rejects_max_frequency_below_range() {
    let mut settings = base_settings();
    settings.simple_filter_parameter.max_frequency = Some(-0.1);
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::MaxFrequencyOutOfRange { value: -0.1 })
    );
}

#[test]
fn accepts_max_frequency_boundaries() {
    let mut settings = base_settings();
    settings.simple_filter_parameter.max_frequency = Some(0.0);
    assert_eq!(validate_filter_settings(&settings, &known_columns()), Ok(()));
    settings.simple_filter_parameter.max_frequency = Some(1.0);
    assert_eq!(validate_filter_settings(&settings, &known_columns()), Ok(()));
}

#[test]
fn rejects_unknown_custom_filter_column() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "not_a_column".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Equals,
        values: vec![CustomFilterValue::Integer(5)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::UnknownColumn { column: "not_a_column".into() })
    );
}

#[test]
fn rejects_equals_with_multiple_values() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Equals,
        values: vec![CustomFilterValue::Integer(5), CustomFilterValue::Integer(6)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::EqualsRequiresExactlyOneValue {
            column: "read_depth".into(),
            actual: 2,
        })
    );
}

#[test]
fn rejects_in_with_no_values() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::In,
        values: vec![],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::InRequiresAtLeastOneValue { column: "read_depth".into() })
    );
}

#[test]
fn rejects_ordered_operator_on_non_numeric_type() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::String,
        operator: CustomFilterOperator::GreaterThan,
        values: vec![CustomFilterValue::String("5".into())],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::OrderedOperatorRequiresNumericType {
            column: "read_depth".into(),
            data_type: "String".into(),
        })
    );
}

#[test]
fn rejects_ordered_operator_with_wrong_value_count() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::LessOrEqual,
        values: vec![CustomFilterValue::Integer(1), CustomFilterValue::Integer(2)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::OrderedOperatorRequiresExactlyOneValue {
            column: "read_depth".into(),
            actual: 2,
        })
    );
}

#[test]
fn rejects_between_with_wrong_value_count() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Between,
        values: vec![CustomFilterValue::Integer(1)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::BetweenRequiresExactlyTwoValues {
            column: "read_depth".into(),
            actual: 1,
        })
    );
}

#[test]
fn rejects_between_with_inverted_bounds() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Between,
        values: vec![CustomFilterValue::Integer(10), CustomFilterValue::Integer(1)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::BetweenBoundsInverted {
            column: "read_depth".into(),
            lower: 10.0,
            upper: 1.0,
        })
    );
}

#[test]
fn accepts_between_with_equal_bounds() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Between,
        values: vec![CustomFilterValue::Integer(5), CustomFilterValue::Integer(5)],
    });
    assert_eq!(validate_filter_settings(&settings, &known_columns()), Ok(()));
}

#[test]
fn rejects_boolean_with_ordered_operator() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "is_hotspot".into(),
        data_type: CustomFilterDataType::Boolean,
        operator: CustomFilterOperator::GreaterThan,
        values: vec![CustomFilterValue::Boolean(true)],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::BooleanOnlyAllowsEqualsOrIn {
            column: "is_hotspot".into(),
            operator: "GreaterThan".into(),
        })
    );
}

#[test]
fn accepts_boolean_with_equals() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "is_hotspot".into(),
        data_type: CustomFilterDataType::Boolean,
        operator: CustomFilterOperator::Equals,
        values: vec![CustomFilterValue::Boolean(true)],
    });
    assert_eq!(validate_filter_settings(&settings, &known_columns()), Ok(()));
}

#[test]
fn rejects_value_type_mismatch() {
    let mut settings = base_settings();
    settings.custom_filters.push(CustomFilter {
        filter_column: "read_depth".into(),
        data_type: CustomFilterDataType::Integer,
        operator: CustomFilterOperator::Equals,
        values: vec![CustomFilterValue::String("not a number".into())],
    });
    assert_eq!(
        validate_filter_settings(&settings, &known_columns()),
        Err(FilterSettingsError::ValueTypeMismatch {
            column: "read_depth".into(),
            expected: "Integer".into(),
            index: 0,
        })
    );
}
