/// Represents raw genomic data for SNV (Single Nucleotide Variant) analysis.
///
/// This struct serves as a container for relational data organized in multiple hash maps,
/// each mapping unique identifiers to their corresponding records. It maintains referential
/// integrity between patients, samples, sequences, analyses, and variant information.
///
/// # Fields
///
/// * `patients` - Maps patient UUIDs to their id, name, and hospital id
/// * `samples` - Maps sample UUIDs to the patient they belong to
/// * `sequences` - Maps sequence UUIDs to sequencing data linked to samples
/// * `seq_ana_maps` - Maps composite keys to relationships between sequences and analyses
/// * `analyses` - Maps analysis UUIDs to the loaded analyses
/// * `simple_variants` - Maps simple variant UUIDs to detailed SNV information including alleles and positions
/// * `analysis_specific_variants` - Maps analysis-specific variant UUIDs to occurrences of variants in specific analyses
/// * `annotations` - Maps annotation UUIDs to annotation name and value; each record exists once
/// * `variant_annotations` - The annotations that every loaded occurrence of a variant has, once per variant
/// * `occurrence_annotations` - The annotations an occurrence has beyond those of its variant
///
/// # Validation
///
/// Use the [`validate`](Self::validate) method to ensure referential integrity across all tables.
/// This checks that all foreign key references point to existing records and that composite keys
/// match their record contents.
///
/// # Example
///
/// ```ignore
/// let raw_data = SnvRawData::default();
/// raw_data.validate().expect("Data integrity check failed");
/// ```
use serde::{ Deserialize, Deserializer, Serialize, Serializer, de::Error as DeError };
use std::collections::HashMap;
use crate::Domain::Error::SnvModelError;
use uuid::Uuid;

/// Ordered like a genome listing: 1 to 22, X, Y, MT (the order of the variants below).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Chromosome {
    #[serde(rename = "1")]
    One,
    #[serde(rename = "2")]
    Two,
    #[serde(rename = "3")]
    Three,
    #[serde(rename = "4")]
    Four,
    #[serde(rename = "5")]
    Five,
    #[serde(rename = "6")]
    Six,
    #[serde(rename = "7")]
    Seven,
    #[serde(rename = "8")]
    Eight,
    #[serde(rename = "9")]
    Nine,
    #[serde(rename = "10")]
    Ten,
    #[serde(rename = "11")]
    Eleven,
    #[serde(rename = "12")]
    Twelve,
    #[serde(rename = "13")]
    Thirteen,
    #[serde(rename = "14")]
    Fourteen,
    #[serde(rename = "15")]
    Fifteen,
    #[serde(rename = "16")]
    Sixteen,
    #[serde(rename = "17")]
    Seventeen,
    #[serde(rename = "18")]
    Eighteen,
    #[serde(rename = "19")]
    Nineteen,
    #[serde(rename = "20")]
    Twenty,
    #[serde(rename = "21")]
    TwentyOne,
    #[serde(rename = "22")]
    TwentyTwo,
    X,
    Y,
    /// The mitochondrial genome.
    #[serde(rename = "MT")]
    MT,
}

impl Chromosome {
    /// The name of the chromosome as it is written in the data and shown in a table
    /// (`1` to `22`, `X`, `Y`, `MT`).
    pub fn label(self) -> &'static str {
        match self {
            Self::One => "1",
            Self::Two => "2",
            Self::Three => "3",
            Self::Four => "4",
            Self::Five => "5",
            Self::Six => "6",
            Self::Seven => "7",
            Self::Eight => "8",
            Self::Nine => "9",
            Self::Ten => "10",
            Self::Eleven => "11",
            Self::Twelve => "12",
            Self::Thirteen => "13",
            Self::Fourteen => "14",
            Self::Fifteen => "15",
            Self::Sixteen => "16",
            Self::Seventeen => "17",
            Self::Eighteen => "18",
            Self::Nineteen => "19",
            Self::Twenty => "20",
            Self::TwentyOne => "21",
            Self::TwentyTwo => "22",
            Self::X => "X",
            Self::Y => "Y",
            Self::MT => "MT",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VariantType {
    Somatic,
    Germline,
    #[serde(rename = "tumor only")]
    TumorOnly,
    Loh,
}

/// The fields of a patient the plugin reads: the id and what the responses show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatientRecord {
    pub id: Uuid,
    pub first_name: String,
    pub last_name: String,
    pub primary_hospital_id: String,
}

/// A sample only links its sequences to the patient.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SampleRecord {
    pub id: Uuid,
    pub patient_id: Uuid,
}

/// A sequence only links an analysis (through `seq_ana_maps`) to a sample.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SequenceRecord {
    pub id: Uuid,
    pub sample_id: Uuid,
}

/// An analysis is loaded only by its id; its display fields come from `GET /getPatientAnalyses`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisRecord {
    pub id: Uuid,
}

/// The occurrence of a variant in an analysis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisSpecificVariantRecord {
    pub id: Uuid,
    pub variant_id: Uuid,
    pub analysis_id: Uuid,
}

/// Position and alleles of a variant; `variant_id` is the variant across patients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimpleVariantRecord {
    pub id: Uuid,
    pub variant_id: Uuid,
    pub reference_allele: String,
    pub alt_allele: String,
    pub variant_type: VariantType,
    pub chromosome: Chromosome,
    pub start_position: i64,
    pub end_position: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnnotationRecord {
    pub id: Uuid,
    pub annotation_name: String,
    pub annotation_value: String,
}

macro_rules! composite_key {
    ($name:ident, $first:ident, $second:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name {
            pub $first: Uuid,
            pub $second: Uuid,
        }

        impl Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: Serializer,
            {
                serializer.serialize_str(&format!("{}:{}", self.$first, self.$second))
            }
        }

        impl<'de> Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: Deserializer<'de>,
            {
                let encoded = String::deserialize(deserializer)?;
                let (first, second) = encoded
                    .split_once(':')
                    .ok_or_else(|| D::Error::custom("composite UUID key must contain ':'"))?;
                Ok(Self {
                    $first: Uuid::parse_str(first).map_err(D::Error::custom)?,
                    $second: Uuid::parse_str(second).map_err(D::Error::custom)?,
                })
            }
        }
    };
}

composite_key!(SeqAnaMapKey, analysis_id, sequence_id);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeqAnaMapRecord {
    pub analysis_id: Uuid,
    pub sequence_id: Uuid,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SnvRawData {
    pub patients: HashMap<Uuid, PatientRecord>,
    pub samples: HashMap<Uuid, SampleRecord>,
    pub sequences: HashMap<Uuid, SequenceRecord>,
    pub seq_ana_maps: HashMap<SeqAnaMapKey, SeqAnaMapRecord>,
    pub analyses: HashMap<Uuid, AnalysisRecord>,
    pub simple_variants: HashMap<Uuid, SimpleVariantRecord>,
    pub analysis_specific_variants: HashMap<Uuid, AnalysisSpecificVariantRecord>,
    pub annotations: HashMap<Uuid, AnnotationRecord>,
    /// `variant_id -> annotation ids` that every loaded occurrence of the variant has (the
    /// general annotations, and patient-specific values all patients share), ordered by id. Held
    /// once per variant instead of once per occurrence.
    pub variant_annotations: HashMap<Uuid, Vec<Uuid>>,
    /// `occurrence_id -> annotation ids` the occurrence has beyond those of its variant, ordered
    /// by id. The annotations of an occurrence are both lists together.
    pub occurrence_annotations: HashMap<Uuid, Vec<Uuid>>,
}

impl SnvRawData {
    /// Checks the identity and the relationships of all records. Fails with the first of:
    ///
    /// - a UUID map key differs from the record's primary key;
    /// - a composite map key differs from the foreign keys stored in its record;
    /// - a required patient, sample, sequence, analysis, variant, occurrence, or annotation
    ///   reference is missing;
    /// - an occurrence cannot be resolved to exactly one `simple_variants` record.
    ///
    /// The error names the broken relationship and keeps the IDs involved. Whether every
    /// analysis belongs to a patient is checked when the variant map is built
    /// (`SnvDataset::try_from_raw_data`).
    pub fn validate(&self) -> Result<(), SnvModelError> {
        macro_rules! validate_record_keys {
            ($records:expr, $table:literal) => {
                for (key, record) in $records {
                    if *key != record.id {
                        return Err(SnvModelError::RecordKeyMismatch {
                            table: $table,
                            key: *key,
                            record_id: record.id,
                        });
                    }
                }
            };
        }

        validate_record_keys!(&self.patients, "patients");
        validate_record_keys!(&self.samples, "samples");
        validate_record_keys!(&self.sequences, "sequences");
        validate_record_keys!(&self.analyses, "analyses");
        validate_record_keys!(&self.simple_variants, "simple_variants");
        validate_record_keys!(&self.analysis_specific_variants, "analysis_specific_variants");
        validate_record_keys!(&self.annotations, "annotations");

        for sample in self.samples.values() {
            if !self.patients.contains_key(&sample.patient_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "samples.patient_id",
                    source_id: sample.id,
                    target_id: sample.patient_id,
                });
            }
        }

        for sequence in self.sequences.values() {
            if !self.samples.contains_key(&sequence.sample_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "sequences.sample_id",
                    source_id: sequence.id,
                    target_id: sequence.sample_id,
                });
            }
        }

        for (key, record) in &self.seq_ana_maps {
            let record_key = SeqAnaMapKey {
                analysis_id: record.analysis_id,
                sequence_id: record.sequence_id,
            };
            if *key != record_key {
                return Err(SnvModelError::CompositeKeyMismatch {
                    table: "seq_ana_maps",
                    key: format!("{}:{}", key.analysis_id, key.sequence_id),
                    record_key: format!("{}:{}", record.analysis_id, record.sequence_id),
                });
            }
            if !self.analyses.contains_key(&record.analysis_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "seq_ana_maps.analysis_id",
                    source_id: record.sequence_id,
                    target_id: record.analysis_id,
                });
            }
            if !self.sequences.contains_key(&record.sequence_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "seq_ana_maps.sequence_id",
                    source_id: record.analysis_id,
                    target_id: record.sequence_id,
                });
            }
        }

        // Counted once, so the check per occurrence is a lookup.
        let mut simple_variant_counts: HashMap<Uuid, usize> = HashMap::new();
        for simple_variant in self.simple_variants.values() {
            *simple_variant_counts.entry(simple_variant.variant_id).or_default() += 1;
        }

        for occurrence in self.analysis_specific_variants.values() {
            if !self.analyses.contains_key(&occurrence.analysis_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "analysis_specific_variants.analysis_id",
                    source_id: occurrence.id,
                    target_id: occurrence.analysis_id,
                });
            }

            let simple_variant_count = simple_variant_counts
                .get(&occurrence.variant_id)
                .copied()
                .unwrap_or(0);
            if simple_variant_count != 1 {
                return Err(SnvModelError::InvalidSimpleVariantCount {
                    variant_id: occurrence.variant_id,
                    count: simple_variant_count,
                });
            }
        }

        for (variant_id, ids) in &self.variant_annotations {
            if !simple_variant_counts.contains_key(variant_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "variant_annotations.variant_id",
                    source_id: ids.first().copied().unwrap_or_default(),
                    target_id: *variant_id,
                });
            }
            if let Some(missing) = ids.iter().find(|id| !self.annotations.contains_key(id)) {
                return Err(SnvModelError::MissingReference {
                    relationship: "variant_annotations.annotation_id",
                    source_id: *variant_id,
                    target_id: *missing,
                });
            }
        }

        for (occurrence_id, ids) in &self.occurrence_annotations {
            if !self.analysis_specific_variants.contains_key(occurrence_id) {
                return Err(SnvModelError::MissingReference {
                    relationship: "occurrence_annotations.analysis_specific_variant_id",
                    source_id: ids.first().copied().unwrap_or_default(),
                    target_id: *occurrence_id,
                });
            }
            if let Some(missing) = ids.iter().find(|id| !self.annotations.contains_key(id)) {
                return Err(SnvModelError::MissingReference {
                    relationship: "occurrence_annotations.annotation_id",
                    source_id: *occurrence_id,
                    target_id: *missing,
                });
            }
        }

        Ok(())
    }
}

impl SnvRawData {
    /// The annotation ids of an occurrence: those of its variant and its own, ordered by id and
    /// without doubles. Empty for an unknown occurrence.
    pub fn occurrence_annotation_ids(&self, occurrence_id: &Uuid) -> Vec<Uuid> {
        let Some(occurrence) = self.analysis_specific_variants.get(occurrence_id) else {
            return Vec::new();
        };
        let shared = self.variant_annotations.get(&occurrence.variant_id).map_or(&[][..], Vec::as_slice);
        let own = self.occurrence_annotations.get(occurrence_id).map_or(&[][..], Vec::as_slice);
        let mut ids: Vec<Uuid> = shared.iter().chain(own).copied().collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    }
}
