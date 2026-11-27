//! `PatientSpecificNames`: which annotation names the configuration declares as patient-specific.
//! A name is written out or a pattern with `*` as the only wildcard; a pattern matches the whole name.
use VariantFilter::Domain::PatientSpecificNames;

fn names(list: &[&str]) -> PatientSpecificNames {
    PatientSpecificNames::new(list.iter().map(|entry| (*entry).to_owned()).collect()).expect("valid names")
}

#[test]
fn a_written_out_name_matches_only_itself() {
    let names = names(&["zygosity"]);
    assert!(names.is_specific("zygosity"));
    assert!(!names.is_specific("zygosity_2"));
    assert!(!names.is_specific("my_zygosity"));
    assert!(!names.is_specific("Zygosity"));
    assert!(!names.is_specific(""));
}

#[test]
fn a_star_matches_any_run_of_characters_including_none() {
    let names = names(&["t_*", "*_count", "a*b*c"]);
    assert!(names.is_specific("t_"));
    assert!(names.is_specific("t_depth"));
    assert!(!names.is_specific("xt_depth"));
    assert!(names.is_specific("read_count"));
    assert!(names.is_specific("_count"));
    assert!(!names.is_specific("read_counts"));
    assert!(names.is_specific("abc"));
    assert!(names.is_specific("aXbYc"));
    assert!(!names.is_specific("aXcYb"));
}

#[test]
fn only_the_star_is_a_wildcard() {
    let names = names(&["a.c", "x?z", "[ab]"]);
    assert!(names.is_specific("a.c"));
    assert!(!names.is_specific("abc"));
    assert!(names.is_specific("x?z"));
    assert!(!names.is_specific("xyz"));
    assert!(names.is_specific("[ab]"));
    assert!(!names.is_specific("a"));
}

#[test]
fn a_lone_star_matches_everything() {
    assert!(names(&["*"]).is_specific("anything"));
    assert!(names(&["*"]).is_specific(""));
}

#[test]
fn an_empty_list_matches_nothing_and_says_so() {
    let names = names(&[]);
    assert!(names.is_empty());
    assert!(!names.is_specific("zygosity"));
}

#[test]
fn an_empty_entry_is_invalid() {
    let error = PatientSpecificNames::new(vec!["zygosity".to_owned(), String::new()]).expect_err("empty entry");
    assert!(error.contains("empty"), "{error}");
}
