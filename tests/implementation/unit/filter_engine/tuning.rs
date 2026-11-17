//! `FilterTuning`: defaults and the fallback rule for missing, empty, invalid, and zero values.
use std::collections::HashMap;
use VariantFilter::Application::filter_tuning::FilterTuning;

fn tuning_from(pairs: &[(&str, &str)]) -> FilterTuning {
    let values: HashMap<String, String> = pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    FilterTuning::from_lookup(|key| values.get(key).cloned())
}

#[test]
fn the_default_block_size_is_4096() {
    assert_eq!(FilterTuning::DEFAULT.block_size, 4096);
    assert_eq!(tuning_from(&[]).block_size, 4096);
}

#[test]
fn a_valid_value_is_used() {
    assert_eq!(tuning_from(&[("VARIANT_FILTER_FILTER_BLOCK_SIZE", "128")]).block_size, 128);
    assert_eq!(tuning_from(&[("VARIANT_FILTER_FILTER_BLOCK_SIZE", " 64 ")]).block_size, 64);
}

#[test]
fn empty_invalid_negative_and_zero_values_fall_back_to_the_default() {
    for value in ["", "   ", "abc", "-5", "0", "1.5"] {
        assert_eq!(
            tuning_from(&[("VARIANT_FILTER_FILTER_BLOCK_SIZE", value)]).block_size,
            4096,
            "value {value:?}"
        );
    }
}
