//! Demo adapter for the VariantFilter SNV source port.
//!
//! Builds, without any database, a payload in the same format that the Molgen query delivers
//! (`sql/snv_loaded.sql`), so that the whole load path (normalization, validation, lookup data)
//! runs unchanged. It is selected by the setting `data_source.mode = "demo"` and exists so that
//! the UI can be built and shown before real data are in the database.
//!
//! The data are made up and deterministic (no real patient data, R-SEC-2). Every requested
//! patient gets one analysis. The first patient is the index and carries all demo variants; every
//! further patient (for example the parents) carries a part of them, so that the family filters
//! (MOI, parents) have something to separate.

use crate::Application::{ analyses::PatientAnalysesSource, load::SnvLoadSource };
use crate::Domain::{
    SnvLoad::{
        AnalysisPipeline,
        AnalysisSelection,
        SelectionCheck,
        AnalysisReferenceGenome,
        AnalysisSample,
        PatientAnalysis,
    },
    VariantFilterError,
};
use serde_json::{ Value, json };
use uuid::Uuid;

/// Number of variants of the index patient.
const VARIANT_COUNT: usize = 300;
/// Share of the index variants that a further patient also carries (in per mille).
const SHARED_PER_MILLE: u64 = 450;
const TIMESTAMP: &str = "2026-01-01T00:00:00";
const GENES: [&str; 12] = [
    "BRCA1", "BRCA2", "TP53", "CFTR", "MYH7", "SCN1A", "LDLR", "APC", "PTEN", "NF1", "COL1A1", "FBN1",
];
const TERMS: [&str; 6] = [
    "missense_variant",
    "stop_gained",
    "synonymous_variant",
    "intron_variant",
    "frameshift_variant",
    "upstream_gene_variant",
];
const CLINVAR_SIGNIFICANCE: [&str; 6] = [
    "Benign",
    "Likely_benign",
    "Uncertain_significance",
    "Likely_pathogenic",
    "Pathogenic",
    "not_provided",
];
const CLINVAR_REVIEW: [&str; 4] = [
    "no_assertion_criteria_provided",
    "criteria_provided,_single_submitter",
    "criteria_provided,_multiple_submitters,_no_conflicts",
    "reviewed_by_expert_panel",
];
const BASES: [&str; 4] = ["A", "C", "G", "T"];
/// The chromosomes the demo variants are spread over.
const CHROMOSOMES: [&str; 6] = ["1", "2", "7", "11", "17", "X"];

/// Fixed constant of [`demo_analysis_id`].
const DEMO_ANALYSIS_MASK: u128 = 0x5a17_c0de_0a11_a175_0000_0000_dead_beef_u128;

/// The id of the one demo analysis of a patient: the patient id XOR a fixed constant, so that
/// the demo analysis list and the demo load agree on it.
pub fn demo_analysis_id(patient_id: Uuid) -> Uuid {
    Uuid::from_u128(patient_id.as_u128() ^ DEMO_ANALYSIS_MASK)
}

/// Lists, without any database, one made-up analysis per patient (`has_snv_data: true`).
#[derive(Debug, Default)]
pub struct DemoPatientAnalysesSource;

impl PatientAnalysesSource for DemoPatientAnalysesSource {
    fn analyses_of(
        &self,
        _user_id: &str,
        patient_id: Uuid
    ) -> Result<Vec<PatientAnalysis>, VariantFilterError> {
        Ok(
            vec![PatientAnalysis {
                analysis_id: demo_analysis_id(patient_id),
                created_at: Some(TIMESTAMP.to_owned()),
                start_of_analysis: Some("2025-12-30T08:00:00".to_owned()),
                date_of_report: Some("2026-01-02T00:00:00".to_owned()),
                pipeline: Some(AnalysisPipeline {
                    name: Some("demo-pipeline".to_owned()),
                    version: Some("1.0".to_owned()),
                }),
                reference_genome: Some(AnalysisReferenceGenome { name: Some("GRCh38".to_owned()) }),
                samples: vec![
                    AnalysisSample {
                        sample_id: Some("DEMO-S1".to_owned()),
                        sample_type: Some("DNA".to_owned()),
                        tissue_type: Some("blood".to_owned()),
                        tumor_cell_content: None,
                    }
                ],
                has_snv_data: true,
            }]
        )
    }
}

#[derive(Debug, Default)]
pub struct DemoSnvSource;

impl SnvLoadSource for DemoSnvSource {
    /// A pair belongs to its patient only if its analysis is the one the demo list offers
    /// (`demo_analysis_id`); every demo analysis has SNV data.
    fn check(
        &self,
        _user_id: &str,
        selections: &[AnalysisSelection]
    ) -> Result<Vec<SelectionCheck>, VariantFilterError> {
        Ok(
            selections
                .iter()
                .map(|selection| SelectionCheck {
                    patient_id: selection.patient_id,
                    analysis_id: selection.analysis_id,
                    belongs_to_patient: selection.analysis_id == demo_analysis_id(selection.patient_id),
                    has_snv_data: true,
                })
                .collect()
        )
    }

    fn load(
        &self,
        _user_id: &str,
        selections: &[AnalysisSelection]
    ) -> Result<String, VariantFilterError> {
        serde_json
            ::to_string(&DemoBuilder::new().build(selections))
            .map_err(|error| VariantFilterError::LoadFailed {
                detail: format!("demo data unavailable: {error}"),
            })
    }
}

/// Small deterministic generator (SplitMix64).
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
}

/// The tables of the payload, filled record by record.
struct DemoBuilder {
    rng: Rng,
    next_id: u128,
    patients: Vec<Value>,
    samples: Vec<Value>,
    sequences: Vec<Value>,
    seq_ana_maps: Vec<Value>,
    analyses: Vec<Value>,
    variants: Vec<Value>,
    simple_variants: Vec<Value>,
    occurrences: Vec<Value>,
    annotations: Vec<Value>,
    annotation_maps: Vec<Value>,
}

/// One demo variant before it is written to the tables.
struct DemoVariant {
    id: Uuid,
    gene: &'static str,
    term: &'static str,
    /// gnomAD allele frequency, written as text like every annotation value.
    gnomad_af: String,
    gnomad_hom: u64,
    clinvar_significance: &'static str,
    clinvar_review: &'static str,
}

impl DemoBuilder {
    fn new() -> Self {
        Self {
            rng: Rng(20_261_203),
            next_id: 0,
            patients: Vec::new(),
            samples: Vec::new(),
            sequences: Vec::new(),
            seq_ana_maps: Vec::new(),
            analyses: Vec::new(),
            variants: Vec::new(),
            simple_variants: Vec::new(),
            occurrences: Vec::new(),
            annotations: Vec::new(),
            annotation_maps: Vec::new(),
        }
    }

    /// Ids of the made-up records. The high bits mark them as demo ids.
    fn next(&mut self) -> Uuid {
        self.next_id += 1;
        Uuid::from_u128((0xde30_u128 << 112) | self.next_id)
    }

    fn build(mut self, chosen: &[AnalysisSelection]) -> Value {
        for (position, selection) in chosen.iter().enumerate() {
            self.add_patient(selection.patient_id, selection.analysis_id, position);
        }
        let analyses: Vec<Uuid> = chosen.iter().map(|selection| selection.analysis_id).collect();
        let variants: Vec<DemoVariant> = (0..VARIANT_COUNT).map(|index| self.add_variant(index)).collect();
        for variant in &variants {
            for (position, analysis_id) in analyses.iter().enumerate() {
                if position == 0 || self.rng.below(1000) < SHARED_PER_MILLE {
                    self.add_occurrence(variant, *analysis_id);
                }
            }
        }
        let selections: Vec<Value> = chosen
            .iter()
            .map(|selection| json!({ "patient_id": selection.patient_id, "analysis_id": selection.analysis_id }))
            .collect();
        json!({
            "selections": selections,
            "patients": self.patients,
            "samples": self.samples,
            "sequences": self.sequences,
            "seq_ana_maps": self.seq_ana_maps,
            "analyses": self.analyses,
            "variants": self.variants,
            "simple_variants": self.simple_variants,
            "analysis_specific_variants": self.occurrences,
            "annotations": self.annotations,
            "annotation_maps": self.annotation_maps,
        })
    }

    /// One patient with sample, sequence, and the chosen analysis.
    fn add_patient(&mut self, patient_id: Uuid, analysis_id: Uuid, position: usize) {
        let label = match position {
            0 => "Index".to_owned(),
            1 => "Parent 1".to_owned(),
            2 => "Parent 2".to_owned(),
            other => format!("Relative {other}"),
        };
        let creator = Uuid::nil();
        self.patients.push(json!({
            "id": patient_id,
            "first_name": label,
            "last_name": "Demo",
            "primary_hospital_id": format!("DEMO-{:04}", position + 1),
            "date_of_birth": "2000-01-01",
            "sex": "u",
            "created_at": TIMESTAMP,
            "changed_at": TIMESTAMP,
            "created_by": creator,
        }));
        let sample_id = self.next();
        self.samples.push(json!({
            "id": sample_id,
            "patient_id": patient_id,
            "tissue_type": "blood",
            "tumor_cell_content": 0.0,
            "sample_id": format!("demo-sample-{}", position + 1),
            "sample_type": "DNA",
            "created_by": creator,
            "changed_at": TIMESTAMP,
            "created_at": TIMESTAMP,
        }));
        let sequence_id = self.next();
        let sequence_file_id = self.next();
        self.sequences.push(json!({
            "id": sequence_id,
            "sample_id": sample_id,
            "file_id": sequence_file_id,
            "sequence_name": format!("demo-sequence-{}", position + 1),
            "sequence_metadata": {},
            "created_at": TIMESTAMP,
            "changed_at": TIMESTAMP,
            "created_by": creator,
        }));
        let reference_genome_id = self.next();
        let pipeline_id = self.next();
        let analysis_file_id = self.next();
        self.analyses.push(json!({
            "id": analysis_id,
            "reference_genome_id": reference_genome_id,
            "pipeline_id": pipeline_id,
            "file_id": analysis_file_id,
            "date_of_report": TIMESTAMP,
            "start_of_analysis": TIMESTAMP,
            "qc": {},
            "changed_at": TIMESTAMP,
            "created_at": TIMESTAMP,
            "created_by": creator,
        }));
        self.seq_ana_maps.push(json!({ "analysis_id": analysis_id, "sequence_id": sequence_id }));
    }

    fn add_variant(&mut self, index: usize) -> DemoVariant {
        let id = self.next();
        self.variants.push(json!({
            "id": id,
            "changed_at": TIMESTAMP,
            "created_at": TIMESTAMP,
            "created_by": Uuid::nil(),
        }));
        let reference_position = (self.rng.below(4) as usize) % BASES.len();
        let reference = BASES[reference_position];
        let alt = BASES[(reference_position + self.rng.below(3) as usize + 1) % BASES.len()];
        let position = 10_000 + ((index / CHROMOSOMES.len()) as i64) * 137 + (self.rng.below(100) as i64);
        let simple_id = self.next();
        self.simple_variants.push(json!({
            "id": simple_id,
            "variant_id": id,
            "reference_allele": reference,
            "alt_allele": alt,
            "variant_type": "germline",
            "reference_allele_hash": hex(reference),
            "alt_allele_hash": hex(alt),
            "chromosome": CHROMOSOMES[index % CHROMOSOMES.len()],
            "start_position": position,
            "end_position": position,
            "created_at": TIMESTAMP,
            "changed_at": TIMESTAMP,
        }));
        // Mostly rare variants, some common ones: 10^-(1..6) spread over the variants.
        let exponent = self.rng.below(6) as i32 + 1;
        let gnomad_af = format!("{:.2e}", (1.0 + self.rng.below(9) as f64) * 10f64.powi(-exponent));
        let gnomad_hom = if exponent <= 2 { self.rng.below(500) } else { 0 };
        DemoVariant {
            id,
            gnomad_af,
            gnomad_hom,
            clinvar_significance: CLINVAR_SIGNIFICANCE[self.rng.below(CLINVAR_SIGNIFICANCE.len() as u64) as usize],
            clinvar_review: CLINVAR_REVIEW[self.rng.below(CLINVAR_REVIEW.len() as u64) as usize],
            // The gene and the consequence belong to the variant, so every patient that carries
            // it has the same values (general annotations, no mismatch warning).
            gene: GENES[index % GENES.len()],
            term: TERMS[(index / GENES.len() + index) % TERMS.len()],
        }
    }

    /// One occurrence of a variant in an analysis with its annotations.
    fn add_occurrence(&mut self, variant: &DemoVariant, analysis_id: Uuid) {
        let occurrence_id = self.next();
        let tool_id = self.next();
        self.occurrences.push(json!({
            "id": occurrence_id,
            "variant_id": variant.id,
            "tool_id": tool_id,
            "analysis_id": analysis_id,
            "changed_at": TIMESTAMP,
            "created_at": TIMESTAMP,
            "created_by": Uuid::nil(),
        }));
        let zygosity = if self.rng.below(10) < 3 { "hom" } else { "het" };
        let ref_count = self.rng.below(60) + 5;
        let alt_count = self.rng.below(60) + 5;
        let annotations = [
            ("zygosity", zygosity.to_owned()),
            ("n_ref_count", ref_count.to_string()),
            ("n_alt_count", alt_count.to_string()),
            ("t_ref_count", ref_count.to_string()),
            ("t_alt_count", alt_count.to_string()),
            ("sequence_ontology", variant.term.to_owned()),
            ("hugo_symbol", variant.gene.to_owned()),
            ("gnomad_af", variant.gnomad_af.clone()),
            ("gnomad_hom_count", variant.gnomad_hom.to_string()),
            ("clinvar_significance", variant.clinvar_significance.to_owned()),
            ("clinvar_review_status", variant.clinvar_review.to_owned()),
        ];
        for (name, value) in annotations {
            let annotation_id = self.next();
            self.annotations.push(json!({
                "id": annotation_id,
                "annotation_name": name,
                "annotation_value": value,
                "changed_at": TIMESTAMP,
                "created_at": TIMESTAMP,
                "created_by": Uuid::nil(),
            }));
            self.annotation_maps.push(json!({
                "annotation_id": annotation_id,
                "analysis_specific_variant_id": occurrence_id,
            }));
        }
    }
}

/// The allele as hexadecimal text, the way the query delivers the hash column.
fn hex(allele: &str) -> String {
    allele.bytes().map(|byte| format!("{byte:02X}")).collect()
}
