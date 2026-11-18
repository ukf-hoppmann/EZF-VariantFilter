use crate::common::{ FixtureBuilder, minimal_settings };
use VariantFilter::{ Application::filter_engine::run_filter, Domain::VariantFilterError };

fn invalid(detail: &str) -> Result<VariantFilter::Application::filter_engine::FilterResult, VariantFilterError> {
    Err(VariantFilterError::InvalidFilterRequest { detail: detail.to_owned() })
}
use uuid::Uuid;

#[test]
fn rejects_an_unknown_index_patient() {
    let mut builder = FixtureBuilder::default();
    builder.add_patient_with_analysis();
    let dataset = builder.build();

    let settings = minimal_settings(Uuid::from_u128(999_999));
    assert_eq!(run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings), invalid("the index patient is not part of the loaded SNV cache"));
}

#[test]
fn rejects_an_unavailable_paternal_patient() {
    let mut builder = FixtureBuilder::default();
    let (index_id, _) = builder.add_patient_with_analysis();
    let dataset = builder.build();

    let mut settings = minimal_settings(index_id);
    settings.complex_filter_parameter.paternal_uuid = Some(Uuid::from_u128(999_999));
    assert_eq!(
        run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings),
        invalid("the paternal patient is not part of the loaded SNV cache")
    );
}

#[test]
fn rejects_an_active_gnomad_filter() {
    let mut builder = FixtureBuilder::default();
    let (index_id, _) = builder.add_patient_with_analysis();
    let dataset = builder.build();

    let mut settings = minimal_settings(index_id);
    settings.simple_filter_parameter.is_gnomad_filter = true;
    assert_eq!(
        run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings),
        invalid("the gnomAD filter is active, but no supported frequency column is loaded yet")
    );
}
