//! Generic value comparisons shared by the built-in simple filters and the custom filters.
//! Callers prepare the value (and decide how a missing value is treated); these functions only
//! compare. Deliberately free of the `Domain` contract types.

#[derive(Debug, Clone, PartialEq)]
pub enum NumberOp<T> {
    Eq(T),
    Ne(T),
    Gt(T),
    Ge(T),
    Lt(T),
    Le(T),
    /// Inclusive on both bounds.
    Between(T, T),
    In(Vec<T>),
}

pub fn compare_number<T: PartialOrd>(actual: T, op: &NumberOp<T>) -> bool {
    match op {
        NumberOp::Eq(expected) => actual == *expected,
        NumberOp::Ne(expected) => actual != *expected,
        NumberOp::Gt(bound) => actual > *bound,
        NumberOp::Ge(bound) => actual >= *bound,
        NumberOp::Lt(bound) => actual < *bound,
        NumberOp::Le(bound) => actual <= *bound,
        NumberOp::Between(lower, upper) => *lower <= actual && actual <= *upper,
        NumberOp::In(allowed) => allowed.iter().any(|expected| actual == *expected),
    }
}

/// Text comparisons ignore ASCII case (gene symbols, annotation values).
#[derive(Debug, Clone, PartialEq)]
pub enum TextOp<'a> {
    Eq(&'a str),
    Ne(&'a str),
    In(Vec<&'a str>),
    /// The text contains the given text (table filters).
    Contains(&'a str),
    NotContains(&'a str),
    StartsWith(&'a str),
    EndsWith(&'a str),
}

pub fn compare_text(actual: &str, op: &TextOp) -> bool {
    match op {
        TextOp::Eq(expected) => actual.eq_ignore_ascii_case(expected),
        TextOp::Ne(expected) => !actual.eq_ignore_ascii_case(expected),
        TextOp::In(allowed) => allowed.iter().any(|expected| actual.eq_ignore_ascii_case(expected)),
        TextOp::Contains(needle) => contains_ignore_ascii_case(actual, needle),
        TextOp::NotContains(needle) => !contains_ignore_ascii_case(actual, needle),
        TextOp::StartsWith(prefix) => {
            let (text, prefix) = (actual.as_bytes(), prefix.as_bytes());
            text.len() >= prefix.len() && text[..prefix.len()].eq_ignore_ascii_case(prefix)
        }
        TextOp::EndsWith(suffix) => {
            let (text, suffix) = (actual.as_bytes(), suffix.as_bytes());
            text.len() >= suffix.len() && text[text.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
        }
    }
}

/// Searches the bytes, so no allocation and no char boundary is involved; an empty needle is
/// contained in every text.
fn contains_ignore_ascii_case(text: &str, needle: &str) -> bool {
    let needle = needle.as_bytes();
    needle.is_empty() ||
        text.as_bytes().windows(needle.len()).any(|window| window.eq_ignore_ascii_case(needle))
}

#[derive(Debug, Clone, PartialEq)]
pub enum BoolOp {
    Eq(bool),
    Ne(bool),
    In(Vec<bool>),
}

pub fn compare_bool(actual: bool, op: &BoolOp) -> bool {
    match op {
        BoolOp::Eq(expected) => actual == *expected,
        BoolOp::Ne(expected) => actual != *expected,
        BoolOp::In(allowed) => allowed.contains(&actual),
    }
}

/// True if any entry of `actual` matches any entry of `allowed`, ignoring ASCII case.
pub fn list_intersects_text(actual: &[String], allowed: &[String]) -> bool {
    any_in_text(actual.iter().map(String::as_str), allowed)
}

/// Like [`list_intersects_text`] for borrowed values.
pub fn any_in_text<'a>(actual: impl IntoIterator<Item = &'a str>, allowed: &[String]) -> bool {
    actual
        .into_iter()
        .any(|value| allowed.iter().any(|expected| value.eq_ignore_ascii_case(expected)))
}

pub fn is_one_of<T: PartialEq>(actual: &T, allowed: &[T]) -> bool {
    allowed.contains(actual)
}
