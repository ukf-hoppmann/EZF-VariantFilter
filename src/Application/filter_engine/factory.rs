//! `FilterFactory`: creates the filters a validated `FilterSettings` payload asks for. The
//! payload stays the single source of truth; inactive filters are not created.
use super::{
    complex::{ CompHetFilter, MoiVariantFilter },
    custom::CustomColumnFilter,
    filter::IFilter,
    simple::{ ImpactFilter, LookupGeneFilter, PanelGeneFilter, ReadDepthFilter },
};
use crate::Domain::SnvFilter::{ FilterSettings, ModeOfInheritance };

pub struct FilterFactory;

impl FilterFactory {
    /// The filter list for `settings`, in creation order. `FilterMain` sorts it by complexity.
    pub fn from_settings(settings: &FilterSettings) -> Vec<Box<dyn IFilter>> {
        let simple = &settings.simple_filter_parameter;
        let complex = &settings.complex_filter_parameter;
        let mut filters: Vec<Box<dyn IFilter>> = Vec::new();

        if simple.is_panel_filter {
            filters.push(Box::new(PanelGeneFilter::new(simple.panel_gene_set.clone())));
        }
        if simple.is_lookup_filter {
            filters.push(Box::new(LookupGeneFilter::new(simple.lookup_gene_set.clone())));
        }
        if simple.is_read_depth_filter && let Some(min_depth) = simple.min_read_depth {
            filters.push(Box::new(ReadDepthFilter::new(min_depth)));
        }
        if simple.is_impact_filter && !simple.impact_set.is_empty() {
            filters.push(Box::new(ImpactFilter::new(simple.impact_set.clone())));
        }
        for custom_filter in &settings.custom_filters {
            filters.push(Box::new(CustomColumnFilter::new(custom_filter.clone())));
        }

        match complex.mode_of_inheritance {
            ModeOfInheritance::Dom => filters.push(Box::new(MoiVariantFilter::dom(complex))),
            ModeOfInheritance::Rec => filters.push(Box::new(MoiVariantFilter::rec(complex))),
            ModeOfInheritance::CompHet => filters.push(Box::new(CompHetFilter::new(complex))),
        }
        filters
    }
}
