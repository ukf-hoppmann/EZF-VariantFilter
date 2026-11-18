//! The value, the filter test, and the sort key of a column for one occurrence.
//!
//! Everything is read from the cached dataset through the lookups (R-CACHE-4): a built-in column
//! through the occurrence's variant and its simple variant, an annotation through the
//! occurrence-to-annotation index. Text is borrowed from the dataset, never copied. A value that
//! cannot be found is [`Value::Missing`].
use super::query::{ Column, ColumnFilter, Join, NumberCmp, SortDirection, Test, TextCmp };
use crate::{
    Application::filter_engine::comparators::{
        NumberOp,
        TextOp,
        compare_number,
        compare_text,
    },
    Domain::{ Annotation::AnnotationKind, Chromosome, SnvLookups, SnvRawData },
};
use std::cmp::Ordering;
use uuid::Uuid;

/// The value of a column for an occurrence.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value<'a> {
    Missing,
    Number(f64),
    /// The raw text of an annotation or an allele, byte for byte.
    Text(&'a str),
    Chromosome(Chromosome),
}

/// The sort key of an occurrence in a column. Missing values come last in both directions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Key<'a> {
    Number(f64),
    Text(&'a str),
    Chromosome(Chromosome),
    Missing,
}

impl Key<'_> {
    /// Orders two keys of the same column. A missing value is after every present value,
    /// whatever the direction; the direction only turns the order of present values.
    pub fn compare(&self, other: &Self, direction: SortDirection) -> Ordering {
        let present = match (self, other) {
            (Key::Missing, Key::Missing) => {
                return Ordering::Equal;
            }
            (Key::Missing, _) => {
                return Ordering::Greater;
            }
            (_, Key::Missing) => {
                return Ordering::Less;
            }
            (Key::Number(a), Key::Number(b)) => a.total_cmp(b),
            (Key::Text(a), Key::Text(b)) => a.cmp(b),
            (Key::Chromosome(a), Key::Chromosome(b)) => a.cmp(b),
            // A column has one kind of key; mixed keys do not occur.
            _ => Ordering::Equal,
        };
        match direction {
            SortDirection::Asc => present,
            SortDirection::Desc => present.reverse(),
        }
    }
}

/// Reads columns of occurrences from one dataset. It only holds references, so it can be shared
/// by the threads of a pass.
#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    raw: &'a SnvRawData,
    lookups: &'a SnvLookups,
}

impl<'a> Reader<'a> {
    pub fn new(raw: &'a SnvRawData, lookups: &'a SnvLookups) -> Self {
        Self { raw, lookups }
    }

    /// The first value of the annotation `name` of an occurrence (the annotations of an
    /// occurrence are ordered by id).
    fn annotation(&self, occurrence: &Uuid, name: &str) -> Option<&'a str> {
        self.lookups
            .annotation_ids(occurrence)
            .iter()
            .filter_map(|id| self.raw.annotations.get(id))
            .find(|annotation| annotation.annotation_name == name)
            .map(|annotation| annotation.annotation_value.as_str())
    }

    pub fn value(&self, column: &Column, occurrence: &Uuid) -> Value<'a> {
        if let Column::Annotation { name, .. } = column {
            return self.annotation(occurrence, name).map_or(Value::Missing, Value::Text);
        }
        let simple_variant = self.raw.analysis_specific_variants
            .get(occurrence)
            .and_then(|occurrence| self.lookups.simple_variant_id(&occurrence.variant_id))
            .and_then(|id| self.raw.simple_variants.get(&id));
        let Some(simple_variant) = simple_variant else {
            return Value::Missing;
        };
        match column {
            Column::Chromosome => Value::Chromosome(simple_variant.chromosome),
            Column::StartPosition => Value::Number(simple_variant.start_position as f64),
            Column::EndPosition => Value::Number(simple_variant.end_position as f64),
            Column::ReferenceAllele => Value::Text(&simple_variant.reference_allele),
            Column::AltAllele => Value::Text(&simple_variant.alt_allele),
            Column::Annotation { .. } => Value::Missing,
        }
    }

    pub fn key(&self, column: &Column, occurrence: &Uuid) -> Key<'a> {
        match self.value(column, occurrence) {
            Value::Missing => Key::Missing,
            Value::Chromosome(chromosome) => Key::Chromosome(chromosome),
            Value::Number(number) => Key::Number(number),
            Value::Text(text) =>
                match column {
                    // A number that does not read as one sorts like a missing value.
                    Column::Annotation { kind: AnnotationKind::Integer, .. } =>
                        text.trim().parse::<f64>().map_or(Key::Missing, Key::Number),
                    _ => Key::Text(text),
                }
        }
    }

    /// Whether the occurrence passes the conditions of one column, evaluated from left to right
    /// with early exit. The value is read once.
    pub fn matches(&self, filter: &ColumnFilter, occurrence: &Uuid) -> bool {
        let value = self.value(&filter.column, occurrence);
        let mut result = test_matches(&filter.first, value);
        for (join, test) in &filter.rest {
            result = match join {
                Join::And => result && test_matches(test, value),
                Join::Or => result || test_matches(test, value),
            };
        }
        result
    }
}

fn is_blank(value: Value<'_>) -> bool {
    match value {
        Value::Missing => true,
        Value::Text(text) => text.trim().is_empty(),
        Value::Number(_) | Value::Chromosome(_) => false,
    }
}

fn as_number(value: Value<'_>) -> Option<f64> {
    match value {
        Value::Number(number) => Some(number),
        Value::Text(text) => text.trim().parse::<f64>().ok(),
        Value::Missing | Value::Chromosome(_) => None,
    }
}

fn as_text(value: Value<'_>) -> Option<&str> {
    match value {
        Value::Text(text) => Some(text.trim()),
        Value::Chromosome(chromosome) => Some(chromosome.label()),
        Value::Missing | Value::Number(_) => None,
    }
}

fn as_bool(value: Value<'_>) -> Option<bool> {
    match as_text(value)?.to_ascii_lowercase().as_str() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

/// One test on one value. A missing value only passes `Blank`; an unparsable number or boolean
/// passes nothing (like the custom filters).
fn test_matches(test: &Test, value: Value<'_>) -> bool {
    match test {
        Test::Blank => is_blank(value),
        Test::NotBlank => !is_blank(value),
        Test::Number(comparison, bound) =>
            as_number(value).is_some_and(|actual| {
                let operation = match comparison {
                    NumberCmp::Eq => NumberOp::Eq(*bound),
                    NumberCmp::Ne => NumberOp::Ne(*bound),
                    NumberCmp::Lt => NumberOp::Lt(*bound),
                    NumberCmp::Le => NumberOp::Le(*bound),
                    NumberCmp::Gt => NumberOp::Gt(*bound),
                    NumberCmp::Ge => NumberOp::Ge(*bound),
                };
                compare_number(actual, &operation)
            }),
        Test::Text(comparison, needle) =>
            as_text(value).is_some_and(|actual| {
                let operation = match comparison {
                    TextCmp::Contains => TextOp::Contains(needle),
                    TextCmp::NotContains => TextOp::NotContains(needle),
                    TextCmp::Equals => TextOp::Eq(needle),
                    TextCmp::NotEqual => TextOp::Ne(needle),
                    TextCmp::StartsWith => TextOp::StartsWith(needle),
                    TextCmp::EndsWith => TextOp::EndsWith(needle),
                };
                compare_text(actual, &operation)
            }),
        Test::Bool { expected, negate } =>
            as_bool(value).is_some_and(|actual| (actual == *expected) != *negate),
    }
}
