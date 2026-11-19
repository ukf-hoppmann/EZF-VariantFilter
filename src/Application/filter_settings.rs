/// Structural validation for the `FilterSettings` REST contract (`TASK-008`).
///
/// This is placed in `Application`: it operates directly on the `Domain::SnvFilter` wire DTOs.
/// It mirrors the existing precedent in
/// `Application/load.rs`, where the load use case validates `Domain::Data::SnvLoad` types
/// directly for the same reason.
///
/// # Scope
///
/// Validates only what can be decided from the settings payload itself:
/// - `max_frequency` lies in the inclusive `0.0..=1.0` range.
/// - Every `CustomFilter` has an operator/value-count/value-type combination that matches its
///   declared `data_type` and `operator` (see `docs/development/interfaces/filter-contract.md`).
/// - Every `CustomFilter::filter_column` is a member of the backend-supplied known-column list.
///
/// Validation that requires the loaded patient cache (parent UUIDs must name loaded patients;
/// selecting the index as a parent or the same patient twice is tolerated but semantically
/// invalid) is out of scope here and belongs to the filter engine (`TASK-009`), which has
/// access to the cache.
use crate::Domain::{
    FilterSettingsError,
    SnvFilter::{
        CustomFilter,
        CustomFilterDataType,
        CustomFilterOperator,
        CustomFilterValue,
        FilterSettings,
    },
};
use std::collections::BTreeSet;

/// Validates a complete `FilterSettings` payload. `known_columns` is the backend-supplied list
/// of columns the UI was allowed to choose from; every `CustomFilter::filter_column` must be a
/// member of it.
pub fn validate_filter_settings(
    settings: &FilterSettings,
    known_columns: &BTreeSet<String>
) -> Result<(), FilterSettingsError> {
    if let Some(max_frequency) = settings.simple_filter_parameter.max_frequency {
        if !(0.0..=1.0).contains(&max_frequency) {
            return Err(FilterSettingsError::MaxFrequencyOutOfRange { value: max_frequency });
        }
    }

    for custom_filter in &settings.custom_filters {
        validate_custom_filter(custom_filter, known_columns)?;
    }

    Ok(())
}

fn validate_custom_filter(
    filter: &CustomFilter,
    known_columns: &BTreeSet<String>
) -> Result<(), FilterSettingsError> {
    if !known_columns.contains(&filter.filter_column) {
        return Err(FilterSettingsError::UnknownColumn { column: filter.filter_column.clone() });
    }

    for (index, value) in filter.values.iter().enumerate() {
        if !value_matches_data_type(value, filter.data_type) {
            return Err(FilterSettingsError::ValueTypeMismatch {
                column: filter.filter_column.clone(),
                expected: format!("{:?}", filter.data_type),
                index,
            });
        }
    }

    if filter.data_type == CustomFilterDataType::Boolean {
        match filter.operator {
            CustomFilterOperator::Equals | CustomFilterOperator::In => {}
            _ => {
                return Err(FilterSettingsError::BooleanOnlyAllowsEqualsOrIn {
                    column: filter.filter_column.clone(),
                    operator: format!("{:?}", filter.operator),
                });
            }
        }
    }

    let is_numeric_type = matches!(
        filter.data_type,
        CustomFilterDataType::Integer | CustomFilterDataType::Float
    );

    match filter.operator {
        CustomFilterOperator::Equals => {
            if filter.values.len() != 1 {
                return Err(FilterSettingsError::EqualsRequiresExactlyOneValue {
                    column: filter.filter_column.clone(),
                    actual: filter.values.len(),
                });
            }
        }
        CustomFilterOperator::In => {
            if filter.values.is_empty() {
                return Err(FilterSettingsError::InRequiresAtLeastOneValue {
                    column: filter.filter_column.clone(),
                });
            }
        }
        | CustomFilterOperator::GreaterThan
        | CustomFilterOperator::GreaterOrEqual
        | CustomFilterOperator::LessThan
        | CustomFilterOperator::LessOrEqual => {
            if !is_numeric_type {
                return Err(FilterSettingsError::OrderedOperatorRequiresNumericType {
                    column: filter.filter_column.clone(),
                    data_type: format!("{:?}", filter.data_type),
                });
            }
            if filter.values.len() != 1 {
                return Err(FilterSettingsError::OrderedOperatorRequiresExactlyOneValue {
                    column: filter.filter_column.clone(),
                    actual: filter.values.len(),
                });
            }
        }
        CustomFilterOperator::Between => {
            if !is_numeric_type {
                return Err(FilterSettingsError::OrderedOperatorRequiresNumericType {
                    column: filter.filter_column.clone(),
                    data_type: format!("{:?}", filter.data_type),
                });
            }
            if filter.values.len() != 2 {
                return Err(FilterSettingsError::BetweenRequiresExactlyTwoValues {
                    column: filter.filter_column.clone(),
                    actual: filter.values.len(),
                });
            }
            let lower = numeric_value(&filter.values[0]);
            let upper = numeric_value(&filter.values[1]);
            if let (Some(lower), Some(upper)) = (lower, upper) {
                if lower > upper {
                    return Err(FilterSettingsError::BetweenBoundsInverted {
                        column: filter.filter_column.clone(),
                        lower,
                        upper,
                    });
                }
            }
        }
    }

    Ok(())
}

fn value_matches_data_type(value: &CustomFilterValue, data_type: CustomFilterDataType) -> bool {
    matches!(
        (value, data_type),
        (CustomFilterValue::Integer(_), CustomFilterDataType::Integer) |
            (CustomFilterValue::Float(_), CustomFilterDataType::Float) |
            (CustomFilterValue::String(_), CustomFilterDataType::String) |
            (CustomFilterValue::Boolean(_), CustomFilterDataType::Boolean)
    )
}

fn numeric_value(value: &CustomFilterValue) -> Option<f64> {
    match value {
        CustomFilterValue::Integer(integer) => Some(*integer as f64),
        CustomFilterValue::Float(float) => Some(*float),
        _ => None,
    }
}
