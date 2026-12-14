/// Module for handling annotation types and values in the variant filter domain.
///
/// This module defines the core data structures and utilities for working with annotations,
/// including different annotation kinds (Zygosity, Integer, Boolean, String) and their
/// interpreted values.
///
/// # Constants
///
/// - `ANNOTATION_TYPE_MAPPING_VERSION`: Version of the annotation type mapping (currently 1)
///
/// # Enums
///
/// - `AnnotationKind`: Represents the type category of an annotation
/// - `Zygosity`: Represents zygosity states (Het, Hom, Loh, Unk)
/// - `TypedAnnotationValue`: Tagged enum containing the interpreted value for an annotation
///
/// # Structs
///
/// - `AnnotationValue`: Complete annotation with ID, raw value, kind, and interpreted value
///
/// # Type Aliases
///
/// - `AnnotationValuesByName`: A map of annotation names to their values
///
/// # Functions
///
/// - `annotation_kind`: Determines the kind of annotation based on its name
/// - `interpret_annotation`: Parses and interprets a raw annotation value into its typed form
use schemars::JsonSchema;
use serde::{ Deserialize, Serialize };
use std::collections::HashMap;
use uuid::Uuid;

pub const ANNOTATION_TYPE_MAPPING_VERSION: u16 = 1;

/// Impact of a variant on the protein (`HIGH` | `MED` | `LOW` | `MODIFIER`), derived from its
/// `sequence_ontology` consequence terms. Also the wire value of the impact filter. The
/// declaration order is part of the published schema, so the type has no ordering; use
/// `Derived::resolve_impact_severity` to pick the most severe one.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum ImpactSeverity {
    #[default]
    High,
    Med,
    Low,
    Modifier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnnotationKind {
    Zygosity,
    Integer,
    Boolean,
    String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Zygosity {
    Het,
    Hom,
    Loh,
    Unk,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum TypedAnnotationValue {
    Zygosity(Zygosity),
    Integer(i64),
    Boolean(bool),
    String(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationValue {
    pub annotation_id: Uuid,
    pub raw_value: String,
    pub kind: AnnotationKind,
    pub interpreted_value: Option<TypedAnnotationValue>,
}

pub type AnnotationValuesByName = HashMap<String, Vec<AnnotationValue>>;

/// The values of a zygosity annotation, as the interpretation accepts them (`interpret_annotation_ref`).
pub const ZYGOSITY_VALUES: [&str; 4] = ["het", "hom", "loh", "unk"];

pub fn annotation_kind(name: &str) -> AnnotationKind {
    match name {
        "zygosity" => AnnotationKind::Zygosity,
        "t_ref_count" | "t_alt_count" | "n_ref_count" | "n_alt_count" => AnnotationKind::Integer,
        "is_tumorsuppressor" | "is_oncogene" | "is_hotspot" | "is_flag" | "is_gene_positive_list" =>
            AnnotationKind::Boolean,
        _ => AnnotationKind::String,
    }
}

/// A typed annotation value that borrows its text from the raw value (`Text`) instead of
/// copying it. The borrowing form of [`TypedAnnotationValue`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TypedValueRef<'a> {
    Zygosity(Zygosity),
    Integer(i64),
    Boolean(bool),
    Text(&'a str),
}

impl TypedValueRef<'_> {
    pub fn to_owned_value(self) -> TypedAnnotationValue {
        match self {
            Self::Zygosity(zygosity) => TypedAnnotationValue::Zygosity(zygosity),
            Self::Integer(number) => TypedAnnotationValue::Integer(number),
            Self::Boolean(flag) => TypedAnnotationValue::Boolean(flag),
            Self::Text(text) => TypedAnnotationValue::String(text.to_owned()),
        }
    }
}

/// Interprets one raw annotation value according to its name (`annotation_kind`) without
/// copying it; `None` when the interpretation fails.
///
/// This is the one mapping from raw to typed values; [`interpret_annotation`] is built on it.
/// Boolean accepts `true`, `false`, `1`, `0` (case-insensitive); boolean, integer, and zygosity
/// are read from the trimmed value; text keeps the raw value byte for byte.
pub fn interpret_annotation_ref<'a>(name: &str, raw_value: &'a str) -> Option<TypedValueRef<'a>> {
    let normalized = raw_value.trim();
    match annotation_kind(name) {
        AnnotationKind::Zygosity =>
            match normalized.to_ascii_lowercase().as_str() {
                "het" => Some(TypedValueRef::Zygosity(Zygosity::Het)),
                "hom" => Some(TypedValueRef::Zygosity(Zygosity::Hom)),
                "loh" => Some(TypedValueRef::Zygosity(Zygosity::Loh)),
                "unk" => Some(TypedValueRef::Zygosity(Zygosity::Unk)),
                _ => None,
            }
        AnnotationKind::Integer => normalized.parse().ok().map(TypedValueRef::Integer),
        AnnotationKind::Boolean =>
            match normalized.to_ascii_lowercase().as_str() {
                "true" | "1" => Some(TypedValueRef::Boolean(true)),
                "false" | "0" => Some(TypedValueRef::Boolean(false)),
                _ => None,
            }
        AnnotationKind::String => Some(TypedValueRef::Text(raw_value)),
    }
}

/// Interprets one raw annotation value according to its name (`annotation_kind`).
///
/// All annotations are loaded by name; there is no closed list, and unknown names stay
/// strings. The raw value is kept byte for byte and is never rewritten, also when the
/// interpretation fails (`interpreted_value` is then `None`). Several records with the same
/// name stay separate values in the vector of `AnnotationValuesByName`. The interpretation
/// itself is [`interpret_annotation_ref`]. A change of the mapping increments
/// `ANNOTATION_TYPE_MAPPING_VERSION`.
pub fn interpret_annotation(annotation_id: Uuid, name: &str, raw_value: &str) -> AnnotationValue {
    AnnotationValue {
        annotation_id,
        raw_value: raw_value.to_owned(),
        kind: annotation_kind(name),
        interpreted_value: interpret_annotation_ref(name, raw_value).map(
            TypedValueRef::to_owned_value
        ),
    }
}

/// The annotation names the configuration declares as patient-specific (`TASK-045`): the same
/// variant has a different value of them in every patient (for example the zygosity or the read
/// depth). Every other annotation is general: it belongs to the variant and is the same in every
/// patient.
///
/// An entry is a written-out name or a pattern. `*` is the only wildcard; it stands for any run of
/// characters, including none. A pattern matches the whole name, and the comparison is exact
/// (case matters). The list may be empty; then no annotation is patient-specific.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PatientSpecificNames {
    entries: Vec<String>,
}

impl PatientSpecificNames {
    /// Checks the entries. An empty entry is invalid because it would match only an empty name.
    pub fn new(entries: Vec<String>) -> Result<Self, String> {
        if entries.iter().any(|entry| entry.is_empty()) {
            return Err("an entry of the list of patient-specific annotations is empty".to_owned());
        }
        Ok(Self { entries })
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn entries(&self) -> &[String] {
        &self.entries
    }

    /// Whether the annotation `name` is patient-specific.
    pub fn is_specific(&self, name: &str) -> bool {
        self.entries.iter().any(|entry| matches_pattern(entry, name))
    }
}

/// `pattern` with `*` as the only wildcard against the whole `name`.
fn matches_pattern(pattern: &str, name: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or("");
    let Some(mut rest) = name.strip_prefix(first) else {
        return false;
    };
    let mut parts: Vec<&str> = parts.collect();
    let Some(last) = parts.pop() else {
        // No star: the whole name has to equal the pattern.
        return rest.is_empty();
    };
    for part in parts {
        match rest.find(part) {
            Some(position) => {
                rest = &rest[position + part.len()..];
            }
            None => {
                return false;
            }
        }
    }
    rest.ends_with(last)
}
