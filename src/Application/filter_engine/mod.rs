/// `FilterMain`: applies one `FilterSettings` evaluation to a cached, validated `SnvDataset`
/// without mutating it (`TASK-009`).
///
/// Like `Application/filter_settings.rs`, this operates directly on the `Domain` contract types,
/// while all inheritance/zygosity rules stay in
/// `Domain::Moi` and derived-value resolution stays in `Domain::Derived`.
///
/// # Pipeline (see "Evaluation order" and "Engine structure" in
/// `docs/development/interfaces/filter-contract.md`)
///
/// 1. Reject unsupported filter settings (active gnomAD filter without a loaded frequency
///    column; any CNV setting — no CNV data exists yet) and validate the rest of the contract
///    (`Application::filter_settings::validate_filter_settings`) against the columns actually
///    present in the loaded dataset.
/// 2. `FilterFactory` creates the active filters from the settings; `FilterMain` orders them by
///    complexity and collects what they declare to read (`FilterNeeds`).
/// 3. `PreparedDataset` builds the data of the run for these needs only: an annotation
///    projection for the index candidates and the declared parents, and a parent index; no
///    filter rescans the whole cache.
/// 4. `FilterMain` runs the filters: consecutive per-variant filters (simple, custom, DOM/REC) in one
///    pass over blocks of candidates, whole-set filters (COMP_HET) as their own stage. Parent
///    variants are only evidence for MOI and never have to pass simple/custom filters.
/// 5. `trim` turns the surviving occurrence ids into a trimmed, still-referentially-valid
///    subset of the original `SnvRawData`.
pub mod comparators;
mod complex;
mod factory;
mod filter;
mod parents;
mod prepared;
mod projection;
mod response;
mod runner;
mod custom;
mod simple;
mod trim;

pub use factory::FilterFactory;
pub use filter::{
    Candidate,
    Evaluation,
    FilterContext,
    FilterNeeds,
    IFilter,
    SetFilter,
    VariantFilter,
    complexity,
};
pub use complex::{ CompHetFilter, MoiVariantFilter };
pub use custom::CustomColumnFilter;
pub use parents::ParentIndex;
pub use prepared::PreparedDataset;
pub use projection::{ AnnotationProjection, ProjectedValue };
pub use response::{ FilterResponseView, SurvivorsView };
pub use runner::FilterMain;
pub use simple::{ ImpactFilter, LookupGeneFilter, PanelGeneFilter, ReadDepthFilter };

use crate::{
    Application::{ filter_settings::validate_filter_settings, filter_tuning::FilterTuning },
    Domain::{ VariantFilterError, RawData::SnvRawData, Dataset::SnvDataset },
    Domain::SnvFilter::FilterSettings,
};
use std::collections::BTreeSet;
use uuid::Uuid;

#[derive(Debug, Clone, PartialEq)]
pub struct FilterResult {
    /// The unfiltered variant shape (`SnvRawData`), trimmed to only the variants that survived
    /// filtering. Still referentially valid (`SnvRawData::validate` succeeds on it).
    pub raw_data: SnvRawData,
    /// The surviving occurrences, ordered by chromosome, start position, and occurrence id, so
    /// the order is the same for every run (and usable for pagination).
    pub occurrence_ids: Vec<Uuid>,
    pub kept_variant_count: usize,
}

/// Applies `settings` to `dataset` with the default tuning and returns the surviving subset.
/// Never mutates `dataset`.
pub fn run_filter(
    dataset: &SnvDataset,
    settings: &FilterSettings
) -> Result<FilterResult, VariantFilterError> {
    run_filter_with(dataset, settings, &FilterTuning::DEFAULT)
}

/// Like [`run_filter`], with explicit tuning (block size of the per-variant pass).
pub fn run_filter_with(
    dataset: &SnvDataset,
    settings: &FilterSettings,
    tuning: &FilterTuning
) -> Result<FilterResult, VariantFilterError> {
    if settings.simple_filter_parameter.is_gnomad_filter {
        return Err(VariantFilterError::InvalidFilterRequest {
            detail: "the gnomAD filter is active, but no supported frequency column is loaded yet".to_owned(),
        });
    }
    if
        settings.simple_filter_parameter.is_cnv_change_filter ||
        settings.complex_filter_parameter.include_cnvs
    {
        return Err(VariantFilterError::InvalidFilterRequest {
            detail: "a CNV filter setting is active, but no CNV data is loaded yet".to_owned(),
        });
    }

    let known_columns = known_custom_filter_columns(&dataset.raw_data);
    validate_filter_settings(settings, &known_columns)?;

    if !dataset.raw_data.patients.contains_key(&settings.index_uuid) {
        return Err(VariantFilterError::InvalidFilterRequest {
            detail: "the index patient is not part of the loaded SNV cache".to_owned(),
        });
    }
    if
        let Some(paternal) = settings.complex_filter_parameter.paternal_uuid &&
        !dataset.raw_data.patients.contains_key(&paternal)
    {
        return Err(VariantFilterError::InvalidFilterRequest {
            detail: "the paternal patient is not part of the loaded SNV cache".to_owned(),
        });
    }
    if
        let Some(maternal) = settings.complex_filter_parameter.maternal_uuid &&
        !dataset.raw_data.patients.contains_key(&maternal)
    {
        return Err(VariantFilterError::InvalidFilterRequest {
            detail: "the maternal patient is not part of the loaded SNV cache".to_owned(),
        });
    }

    let filters = FilterFactory::from_settings(settings);
    let main = FilterMain::new(filters, tuning);
    let needs = main.needs();
    let prepared = PreparedDataset::new(dataset, settings.index_uuid, &needs);
    let ctx = prepared.context();
    let mut survivors = main.run(&ctx, prepared.index_candidates());
    survivors.sort_by_key(|candidate| {
        (candidate.variant.chromosome, candidate.variant.start_position, candidate.occurrence_id)
    });

    let occurrence_ids: Vec<Uuid> = survivors
        .iter()
        .map(|candidate| candidate.occurrence_id)
        .collect();
    let kept_occurrence_ids: BTreeSet<Uuid> = occurrence_ids.iter().copied().collect();
    let raw_data = trim::trim_to_occurrences(&dataset.raw_data, &kept_occurrence_ids);
    Ok(FilterResult {
        kept_variant_count: occurrence_ids.len(),
        occurrence_ids,
        raw_data,
    })
}

fn known_custom_filter_columns(raw: &SnvRawData) -> BTreeSet<String> {
    raw.annotations
        .values()
        .map(|annotation| annotation.annotation_name.clone())
        .collect()
}
