//! The response of `POST /filterSnvData` has the content of the trimmed copy of the dataset and
//! the shape of `FilterResultResponse`; the filtered-result cache can serve the same ids later.

#[allow(dead_code)]
#[path = "../../filter/common.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../functional/filters/family_dataset.rs"]
mod family_dataset;
#[allow(dead_code)]
#[path = "../../helpers/fake_host.rs"]
mod fake_host;
#[path = "../../helpers/response_shape.rs"]
mod response_shape;
#[path = "../../helpers/trim_oracle.rs"]
mod trim_oracle;

use family_dataset::{ build_family, family_payload };
use fake_host::{ filter_with, get_cache, load_patients, plugin_with_fake_database, set_fake_payload };
use response_shape::FilterResultResponse;
use serde_json::Value;
use std::collections::BTreeSet;
use VariantFilter::{
    Application::filter_engine::run_filter,
    Domain::{ SnvDataset, SnvFilter::FilterSettings, SnvRawData },
};

const SESSION: &str = "session-filter-response";
const USER: &str = "user-a";

#[test]
fn the_response_has_the_content_of_the_trimmed_copy() {
    let family = build_family();
    set_fake_payload(family_payload(&family));
    let plugin = plugin_with_fake_database();
    load_patients(&*plugin, USER, SESSION, &[family.index, family.father, family.mother])
        .expect("load succeeds");

    let cache: Value = serde_json::from_slice(&get_cache(&*plugin, USER, SESSION).expect("cache").body)
        .expect("cache response is JSON");
    let raw: SnvRawData = serde_json::from_value(cache["raw_data"].clone()).expect("raw data");
    let dataset = SnvDataset::try_from_raw_data(raw).expect("dataset");

    let mut settings = FilterSettings { index_uuid: family.index, ..Default::default() };
    settings.complex_filter_parameter.paternal_uuid = Some(family.father);
    settings.complex_filter_parameter.maternal_uuid = Some(family.mother);
    settings.complex_filter_parameter.check_for_denovo = true;
    let result = run_filter(&dataset, &VariantFilter::Domain::SnvLookups::build(&dataset), &settings).expect("direct run");
    let kept: BTreeSet<_> = result.occurrence_ids.iter().copied().collect();
    let expected = serde_json::to_value(trim_oracle::trim_to_occurrences(&dataset.raw_data, &kept))
        .expect("oracle serializes");

    let json = serde_json::to_value(&settings).expect("settings serialize");
    let response = filter_with(&*plugin, USER, SESSION, &json).expect("filter succeeds");
    assert_eq!(response.status, 200);
    let body: FilterResultResponse = serde_json::from_slice(&response.body).expect("response shape");
    assert_eq!(body.kept_variant_count, result.kept_variant_count);
    assert!(body.kept_variant_count > 1, "the family must have several surviving variants");
    assert_eq!(body.raw_data, expected);

    let written: SnvRawData = serde_json::from_value(body.raw_data).expect("SnvRawData shape");
    written.validate().expect("the response must be referentially valid");
}
