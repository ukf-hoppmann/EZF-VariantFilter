//! The values, the filter test, and the sort key of a column for one row (a variant).
//!
//! Everything is read from the cached dataset through the lookups (R-CACHE-4): a built-in column
//! through the row's simple variant, a general annotation through the row's general ids, and a
//! patient-specific annotation through the ids of that patient's first occurrence of the row's
//! SNV. Text is borrowed from the dataset, never copied. A general annotation may hold several
//! values of one name (`sequence_ontology`): a filter passes a row when one of the values passes,
//! and the sort key is the values in alphabetical order, read as one text. A value that cannot be
//! found is [`Value::Missing`].
use super::query::{ Column, ColumnFilter, Join, NumberCmp, SortDirection, Test, TextCmp };
use crate::{
    Application::filter_engine::comparators::{
        NumberOp,
        TextOp,
        compare_number,
        compare_text,
    },
    Domain::{ Annotation::AnnotationKind, Chromosome, SnvLookups, SnvRawData, VariantType },
};
use std::{ borrow::Cow, cmp::Ordering };
use uuid::Uuid;

/// One value of a column for a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Value<'a> {
    Missing,
    Number(f64),
    /// The raw text of an annotation or an allele, byte for byte.
    Text(&'a str),
    Chromosome(Chromosome),
}

/// The sort key of a row in a column. Missing values come last in both directions.
#[derive(Debug, Clone, PartialEq)]
pub enum Key<'a> {
    Number(f64),
    Text(Cow<'a, str>),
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
            (Key::Text(a), Key::Text(b)) => a.as_ref().cmp(b.as_ref()),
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

/// The values of a column for a row: none, one, or several (general annotations only).
#[derive(Debug, Clone, PartialEq)]
pub enum Values<'a> {
    None,
    One(Value<'a>),
    Many(Vec<Value<'a>>),
}

impl<'a> Values<'a> {
    pub fn as_slice(&self) -> &[Value<'a>] {
        match self {
            Values::None => &[],
            Values::One(value) => std::slice::from_ref(value),
            Values::Many(values) => values,
        }
    }
}

/// Reads columns of rows from one dataset. It only holds references, so it can be shared by the
/// threads of a pass.
#[derive(Debug, Clone, Copy)]
pub struct Reader<'a> {
    raw: &'a SnvRawData,
    lookups: &'a SnvLookups,
}

impl<'a> Reader<'a> {
    pub fn new(raw: &'a SnvRawData, lookups: &'a SnvLookups) -> Self {
        Self { raw, lookups }
    }

    /// The values of the annotation `name` among `ids` (ordered by id), as texts.
    fn annotation_values(&self, ids: &[Uuid], name: &str) -> Values<'a> {
        let mut found: Vec<Value<'a>> = ids
            .iter()
            .filter_map(|id| self.raw.annotations.get(id))
            .filter(|annotation| annotation.annotation_name == name)
            .map(|annotation| Value::Text(annotation.annotation_value.as_str()))
            .collect();
        // The same text twice is one value (the patients' occurrences may not share a record).
        let mut seen: Vec<&str> = Vec::with_capacity(found.len());
        found.retain(|value| match value {
            Value::Text(text) if seen.contains(text) => false,
            Value::Text(text) => {
                seen.push(text);
                true
            }
            _ => true,
        });
        match found.len() {
            0 => Values::None,
            1 => Values::One(found.remove(0)),
            _ => Values::Many(found),
        }
    }

    pub fn values(&self, column: &Column, row: &Uuid) -> Values<'a> {
        match column {
            Column::General { name, .. } => self.annotation_values(self.lookups.general_ids(row), name),
            Column::Specific { patient, name, .. } =>
                self.annotation_values(self.lookups.row_specific_ids(patient, row), name),
            _ => {
                let simple_variant = self.lookups
                    .simple_variant_id(row)
                    .and_then(|id| self.raw.simple_variants.get(&id));
                let Some(simple_variant) = simple_variant else {
                    return Values::None;
                };
                Values::One(match column {
                    Column::Chromosome => Value::Chromosome(simple_variant.chromosome),
                    Column::StartPosition => Value::Number(simple_variant.start_position as f64),
                    Column::EndPosition => Value::Number(simple_variant.end_position as f64),
                    Column::ReferenceAllele => Value::Text(&simple_variant.reference_allele),
                    Column::AltAllele => Value::Text(&simple_variant.alt_allele),
                    Column::VariantType => Value::Text(variant_type_label(simple_variant.variant_type)),
                    Column::General { .. } | Column::Specific { .. } => {
                        return Values::None;
                    }
                })
            }
        }
    }

    pub fn key(&self, column: &Column, row: &Uuid) -> Key<'a> {
        let values = self.values(column, row);
        let value = match &values {
            Values::None => {
                return Key::Missing;
            }
            Values::One(value) => *value,
            Values::Many(values) => {
                // Several values: sorted by text, read as one text (decided 2026-11-27).
                let mut texts: Vec<&'a str> = values
                    .iter()
                    .filter_map(|value| match value {
                        Value::Text(text) => Some(*text),
                        _ => None,
                    })
                    .collect();
                texts.sort_unstable();
                return Key::Text(Cow::Owned(texts.join(", ")));
            }
        };
        match value {
            Value::Missing => Key::Missing,
            Value::Chromosome(chromosome) => Key::Chromosome(chromosome),
            Value::Number(number) => Key::Number(number),
            Value::Text(text) =>
                match column.annotation_kind() {
                    // A number that does not read as one sorts like a missing value.
                    Some(AnnotationKind::Integer) =>
                        text.trim().parse::<f64>().map_or(Key::Missing, Key::Number),
                    _ => Key::Text(Cow::Borrowed(text)),
                }
        }
    }

    /// Whether the row passes the conditions of one column, evaluated from left to right with
    /// early exit. A test passes when one of the values of the row passes it; a row without a
    /// value is tested once as a missing value.
    pub fn matches(&self, filter: &ColumnFilter, row: &Uuid) -> bool {
        let values = self.values(&filter.column, row);
        let values = values.as_slice();
        let passes = |test: &Test| {
            if values.is_empty() {
                test_matches(test, Value::Missing)
            } else {
                values.iter().any(|value| test_matches(test, *value))
            }
        };
        let mut result = passes(&filter.first);
        for (join, test) in &filter.rest {
            result = match join {
                Join::And => result && passes(test),
                Join::Or => result || passes(test),
            };
        }
        result
    }
}

/// The text of a variant type as it appears in the raw data and in a row (`variant_type`).
pub fn variant_type_label(variant_type: VariantType) -> &'static str {
    match variant_type {
        VariantType::Somatic => "somatic",
        VariantType::Germline => "germline",
        VariantType::TumorOnly => "tumor only",
        VariantType::Loh => "loh",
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
