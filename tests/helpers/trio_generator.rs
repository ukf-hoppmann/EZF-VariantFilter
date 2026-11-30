//! Generator for synthetic trio data (index, father, mother) used by the filter benchmark.
//!
//! The data are made up: names are fixed placeholders, values come from a small deterministic
//! random generator with a fixed seed. No real patient data (R-SEC-2).
use chrono::{ NaiveDate, NaiveDateTime };
use serde_json::json;
use uuid::Uuid;
use VariantFilter::Domain::{
    AnalysisRecord,
    AnalysisSpecificVariantRecord,
    AnnotationMapKey,
    AnnotationMapRecord,
    AnnotationRecord,
    Chromosome,
    PatientRecord,
    PatientSex,
    SampleRecord,
    SeqAnaMapKey,
    SeqAnaMapRecord,
    SequenceRecord,
    SimpleVariantRecord,
    SnvRawData,
    VariantRecord,
    VariantType,
};

/// What the generator builds.
#[derive(Debug, Clone, Copy)]
pub struct TrioParameters {
    /// Number of variants of the index patient.
    pub index_variants: usize,
    /// Annotations per occurrence, at least 6 (zygosity, four read counts, and the
    /// `sequence_ontology` term); the rest are filler annotations.
    pub annotations_per_occurrence: usize,
    /// Share (0.0 to 1.0) of the index variants that the father and the mother also carry.
    pub shared_with_parents: f64,
    pub seed: u64,
}

impl TrioParameters {
    pub fn new(index_variants: usize) -> Self {
        Self {
            index_variants,
            annotations_per_occurrence: 40,
            shared_with_parents: 0.3,
            seed: 20_261_118,
        }
    }
}

/// The generated raw data with the ids a filter request needs. The caller builds the dataset
/// (`SnvDataset::try_from_raw_data`), so it can time that step.
#[allow(unused)]
pub struct TrioRawData {
    pub raw: SnvRawData,
    pub index: Uuid,
    pub father: Uuid,
    pub mother: Uuid,
}

/// Small deterministic generator (SplitMix64); enough for test data, no extra crate.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    fn fraction(&mut self) -> f64 {
        (self.next() >> 11) as f64 / ((1u64 << 53) as f64)
    }
}

const CHROMOSOMES: [Chromosome; 5] = [
    Chromosome::One,
    Chromosome::Two,
    Chromosome::Three,
    Chromosome::Seven,
    Chromosome::X,
];
const BASES: [&str; 4] = ["A", "C", "G", "T"];
const TERMS: [&str; 6] = [
    "missense_variant",
    "stop_gained",
    "synonymous_variant",
    "intron_variant",
    "frameshift_variant",
    "upstream_gene_variant",
];

fn timestamp() -> NaiveDateTime {
    NaiveDateTime::parse_from_str("2026-08-20 12:00:00", "%Y-%m-%d %H:%M:%S").expect(
        "constant timestamp is valid"
    )
}

struct Builder {
    raw: SnvRawData,
    next_id: u128,
    rng: Rng,
    annotations_per_occurrence: usize,
}

impl Builder {
    fn next(&mut self) -> Uuid {
        self.next_id += 1;
        Uuid::from_u128(self.next_id)
    }

    /// A patient with its own sample, sequence, and analysis; returns `(patient, analysis)`.
    fn add_patient(&mut self, label: &str) -> (Uuid, Uuid) {
        let patient_id = self.next();
        self.raw.patients.insert(patient_id, PatientRecord {
            id: patient_id,
            first_name: label.into(),
            last_name: "Benchmark".into(),
            primary_hospital_id: format!("B-{label}"),
            date_of_birth: NaiveDate::from_ymd_opt(1980, 1, 1).expect("constant date is valid"),
            sex: PatientSex::Undefined,
            created_at: timestamp(),
            changed_at: timestamp(),
            created_by: patient_id,
        });
        let sample_id = self.next();
        self.raw.samples.insert(sample_id, SampleRecord {
            id: sample_id,
            patient_id,
            tissue_type: "blood".into(),
            tumor_cell_content: 0.0,
            sample_id: format!("sample-{label}"),
            sample_type: "DNA".into(),
            created_by: patient_id,
            changed_at: timestamp(),
            created_at: timestamp(),
        });
        let sequence_id = self.next();
        let sequence_file_id = self.next();
        self.raw.sequences.insert(sequence_id, SequenceRecord {
            id: sequence_id,
            sample_id,
            file_id: sequence_file_id,
            sequence_name: format!("sequence-{label}"),
            sequence_metadata: json!({}),
            created_at: timestamp(),
            changed_at: timestamp(),
            created_by: patient_id,
        });
        let analysis_id = self.next();
        let reference_genome_id = self.next();
        let pipeline_id = self.next();
        let analysis_file_id = self.next();
        self.raw.analyses.insert(analysis_id, AnalysisRecord {
            id: analysis_id,
            reference_genome_id,
            pipeline_id,
            file_id: analysis_file_id,
            date_of_report: timestamp(),
            start_of_analysis: timestamp(),
            qc: json!({}),
            changed_at: timestamp(),
            created_at: timestamp(),
            created_by: patient_id,
        });
        self.raw.seq_ana_maps.insert(SeqAnaMapKey { analysis_id, sequence_id }, SeqAnaMapRecord {
            analysis_id,
            sequence_id,
        });
        (patient_id, analysis_id)
    }

    fn add_variant(&mut self, index: usize) -> Uuid {
        let variant_id = self.next();
        self.raw.variants.insert(variant_id, VariantRecord {
            id: variant_id,
            changed_at: timestamp(),
            created_at: timestamp(),
            created_by: variant_id,
        });
        let reference = BASES[self.rng.below(4) as usize];
        let alt = BASES[((self.rng.below(3) + 1) as usize + BASES.iter().position(|b| *b == reference).unwrap_or(0)) % 4];
        let simple_variant_id = self.next();
        self.raw.simple_variants.insert(simple_variant_id, SimpleVariantRecord {
            id: simple_variant_id,
            variant_id,
            reference_allele: reference.into(),
            alt_allele: alt.into(),
            variant_type: VariantType::Germline,
            reference_allele_hash: [0; 32],
            alt_allele_hash: [0; 32],
            chromosome: CHROMOSOMES[index % CHROMOSOMES.len()],
            start_position: (index / CHROMOSOMES.len()) as i64 + 1,
            end_position: (index / CHROMOSOMES.len()) as i64 + 1,
            created_at: timestamp(),
            changed_at: timestamp(),
        });
        variant_id
    }

    /// One occurrence with `annotations_per_occurrence` annotations.
    fn add_occurrence(&mut self, variant_id: Uuid, analysis_id: Uuid) {
        let occurrence_id = self.next();
        let tool_id = self.next();
        self.raw.analysis_specific_variants.insert(occurrence_id, AnalysisSpecificVariantRecord {
            id: occurrence_id,
            variant_id,
            tool_id,
            analysis_id,
            changed_at: timestamp(),
            created_at: timestamp(),
            created_by: occurrence_id,
        });
        let zygosity = if self.rng.below(10) < 3 { "hom" } else { "het" };
        let alt_count = self.rng.below(60) as i64;
        let ref_count = self.rng.below(60) as i64;
        let term = TERMS[self.rng.below(TERMS.len() as u64) as usize];
        let fixed: [(&str, String); 6] = [
            ("zygosity", zygosity.to_owned()),
            ("n_ref_count", ref_count.to_string()),
            ("n_alt_count", alt_count.to_string()),
            ("t_ref_count", ref_count.to_string()),
            ("t_alt_count", alt_count.to_string()),
            ("sequence_ontology", term.to_owned()),
        ];
        for (name, value) in fixed {
            self.add_annotation(occurrence_id, name, value);
        }
        for filler in FIXED_ANNOTATIONS..self.annotations_per_occurrence {
            let value = self.rng.fraction().to_string();
            self.add_annotation(occurrence_id, &format!("filler_{filler}"), value);
        }
    }

    fn add_annotation(&mut self, occurrence_id: Uuid, name: &str, value: String) {
        let annotation_id = self.next();
        self.raw.annotations.insert(annotation_id, AnnotationRecord {
            id: annotation_id,
            annotation_name: name.into(),
            annotation_value: value,
            changed_at: timestamp(),
            created_at: timestamp(),
            created_by: annotation_id,
        });
        self.raw.annotation_maps.insert(
            AnnotationMapKey { annotation_id, analysis_specific_variant_id: occurrence_id },
            AnnotationMapRecord { annotation_id, analysis_specific_variant_id: occurrence_id }
        );
    }
}

/// Number of annotations every occurrence carries before the fillers.
const FIXED_ANNOTATIONS: usize = 6;

/// Builds the trio raw data. Validation is left to `SnvDataset::try_from_raw_data`, which the
/// caller runs (and may time).
pub fn generate_trio(parameters: TrioParameters) -> TrioRawData {
    assert!(
        parameters.annotations_per_occurrence >= FIXED_ANNOTATIONS,
        "at least {} annotations per occurrence are needed",
        FIXED_ANNOTATIONS
    );
    let mut builder = Builder {
        raw: SnvRawData::default(),
        next_id: 0,
        rng: Rng(parameters.seed),
        annotations_per_occurrence: parameters.annotations_per_occurrence,
    };
    let (index, index_analysis) = builder.add_patient("index");
    let (father, father_analysis) = builder.add_patient("father");
    let (mother, mother_analysis) = builder.add_patient("mother");

    for position in 0..parameters.index_variants {
        let variant_id = builder.add_variant(position);
        builder.add_occurrence(variant_id, index_analysis);
        if builder.rng.fraction() < parameters.shared_with_parents {
            builder.add_occurrence(variant_id, father_analysis);
            builder.add_occurrence(variant_id, mother_analysis);
        }
    }

    TrioRawData { raw: builder.raw, index, father, mother }
}
