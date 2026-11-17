//! Der Testdatensatz: eine Familie (Index, Vater, Mutter) mit absichtlich unterschiedlichen
//! Varianten. Jede Zeile ist so gebaut, dass bestimmte Filter sie behalten oder entfernen.
use crate::common::FixtureBuilder;
use VariantFilter::Domain::{ Chromosome, SnvDataset };
use uuid::Uuid;

pub struct Row {
    pub pos: i64,
    pub gene: &'static str,
    /// Sequence-Ontology-Terme; mehrere = mehrere Konsequenzen (der schwerste Impact zählt).
    pub consequences: &'static [&'static str],
    /// (t_ref_count, t_alt_count); `None` = keine Tiefe ableitbar.
    pub counts: Option<(i64, i64)>,
    pub clinvar: &'static str,
    /// Zygosität von Index, Vater, Mutter; `None` = Variante nicht vorhanden (Wildtyp).
    pub index: Option<&'static str>,
    pub father: Option<&'static str>,
    pub mother: Option<&'static str>,
    pub note: &'static str,
}

pub const ROWS: &[Row] = &[
    Row { pos: 1001, gene: "BRCA1", consequences: &["stop_gained"], counts: Some((40, 40)), clinvar: "pathogenic", index: Some("het"), father: Some("het"), mother: None, note: "vom Vater geerbt; BRCA1-Paar mit 1002" },
    Row { pos: 1002, gene: "BRCA1", consequences: &["missense_variant"], counts: Some((30, 30)), clinvar: "likely_pathogenic", index: Some("het"), father: None, mother: Some("het"), note: "von der Mutter geerbt; BRCA1-Paar mit 1001" },
    Row { pos: 1003, gene: "TP53", consequences: &["missense_variant"], counts: Some((10, 5)), clinvar: "uncertain", index: Some("het"), father: None, mother: None, note: "de novo, niedrige Tiefe (15)" },
    Row { pos: 1004, gene: "TP53", consequences: &["synonymous_variant"], counts: Some((50, 50)), clinvar: "benign", index: Some("hom"), father: Some("het"), mother: Some("het"), note: "rezessiv, beide Eltern Träger" },
    Row { pos: 1005, gene: "CFTR", consequences: &["frameshift_variant"], counts: Some((20, 10)), clinvar: "pathogenic", index: Some("het"), father: None, mother: None, note: "de novo, schwerer Impact" },
    Row { pos: 1006, gene: "CFTR", consequences: &["intron_variant"], counts: None, clinvar: "benign", index: Some("het"), father: Some("het"), mother: None, note: "keine Tiefe ableitbar" },
    Row { pos: 1007, gene: "MLH1", consequences: &["splice_region_variant"], counts: Some((15, 10)), clinvar: "uncertain", index: Some("hom"), father: Some("hom"), mother: None, note: "homozygot, Vater homozygot" },
    Row { pos: 1008, gene: "APC", consequences: &["missense_variant"], counts: Some((25, 20)), clinvar: "likely_pathogenic", index: Some("het"), father: None, mother: None, note: "de novo; APC-Paar mit 1009" },
    Row { pos: 1009, gene: "APC", consequences: &["missense_variant", "synonymous_variant"], counts: Some((35, 35)), clinvar: "uncertain", index: Some("het"), father: Some("het"), mother: None, note: "mehrere Konsequenzen (MED gewinnt vor LOW)" },
    Row { pos: 1010, gene: "PTEN", consequences: &[], counts: Some((60, 40)), clinvar: "uncertain", index: Some("het"), father: None, mother: Some("het"), note: "keine Konsequenz bekannt" },
    Row { pos: 9000, gene: "BRCA2", consequences: &["stop_gained"], counts: Some((30, 30)), clinvar: "pathogenic", index: None, father: Some("het"), mother: None, note: "nur beim Vater, nie ein Index-Kandidat" },
];

pub struct Family {
    pub dataset: SnvDataset,
    pub index: Uuid,
    pub father: Uuid,
    pub mother: Uuid,
}

pub fn build_family() -> Family {
    let mut builder = FixtureBuilder::default();
    let (index, index_analysis) = builder.add_patient_with_analysis();
    let (father, father_analysis) = builder.add_patient_with_analysis();
    let (mother, mother_analysis) = builder.add_patient_with_analysis();

    for row in ROWS {
        let variant = builder.add_variant(Chromosome::Seven, row.pos, "A", "G");
        let mut annotations: Vec<(&str, String)> = vec![
            ("hugo_symbol", row.gene.to_owned()),
            ("clinvar_significance", row.clinvar.to_owned())
        ];
        for term in row.consequences {
            annotations.push(("sequence_ontology", (*term).to_owned()));
        }
        if let Some((reference, alt)) = row.counts {
            annotations.push(("t_ref_count", reference.to_string()));
            annotations.push(("t_alt_count", alt.to_string()));
        }
        let annotations: Vec<(&str, &str)> = annotations
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();

        for (analysis, zygosity) in [
            (index_analysis, row.index),
            (father_analysis, row.father),
            (mother_analysis, row.mother),
        ] {
            if let Some(zygosity) = zygosity {
                builder.add_occurrence(variant, analysis, zygosity, &annotations);
            }
        }
    }
    Family { dataset: builder.build(), index, father, mother }
}

/// The family as the JSON text that the Molgen database query delivers to `/loadSnvData`
/// (tables as arrays, allele hashes as hex text, one analysis selection per patient).
pub fn family_payload(family: &Family) -> String {
    use serde_json::{ Value, json };
    let raw = &family.dataset.raw_data;
    fn rows<K, V: serde::Serialize>(map: &std::collections::HashMap<K, V>) -> Vec<Value> {
        map.values().map(|record| serde_json::to_value(record).expect("record serializes")).collect()
    }
    let mut simple_variants = rows(&raw.simple_variants);
    for record in &mut simple_variants {
        for field in ["reference_allele_hash", "alt_allele_hash"] {
            record[field] = json!("00");
        }
    }
    let selections: Vec<Value> = [family.index, family.father, family.mother]
        .into_iter()
        .map(|patient| {
            let sample = raw.samples.values().find(|sample| sample.patient_id == patient).unwrap();
            let sequence = raw.sequences.values().find(|sequence| sequence.sample_id == sample.id).unwrap();
            let map = raw.seq_ana_maps.values().find(|map| map.sequence_id == sequence.id).unwrap();
            json!({ "patient_id": patient, "analysis_id": map.analysis_id })
        })
        .collect();
    json!({
        "selections": selections,
        "patients": rows(&raw.patients),
        "samples": rows(&raw.samples),
        "sequences": rows(&raw.sequences),
        "seq_ana_maps": rows(&raw.seq_ana_maps),
        "analyses": rows(&raw.analyses),
        "variants": rows(&raw.variants),
        "simple_variants": simple_variants,
        "analysis_specific_variants": rows(&raw.analysis_specific_variants),
        "annotations": rows(&raw.annotations),
        "annotation_maps": rows(&raw.annotation_maps),
    }).to_string()
}
