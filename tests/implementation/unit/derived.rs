//! Derived simple-filter values in `Domain::Derived`.
use VariantFilter::Domain::Annotation::ImpactSeverity;
use VariantFilter::Domain::Derived::*;

#[test]
fn resolves_severity_from_worst_known_consequence() {
    assert_eq!(
        resolve_impact_severity(["synonymous_variant", "missense_variant"].into_iter()),
        Some(ImpactSeverity::Med)
    );
}

#[test]
fn resolves_severity_none_for_unknown_terms() {
    assert_eq!(resolve_impact_severity(["not_a_real_term"].into_iter()), None);
}

#[test]
fn resolves_read_depth_prefers_smaller_of_both_known() {
    assert_eq!(resolve_read_depth(Some(10), Some(10), Some(5), Some(5)), Some(10));
    assert_eq!(resolve_read_depth(Some(30), Some(10), Some(5), Some(5)), Some(10));
}

#[test]
fn resolves_read_depth_uses_only_known_side() {
    assert_eq!(resolve_read_depth(Some(30), Some(10), None, None), Some(40));
    assert_eq!(resolve_read_depth(None, None, Some(5), Some(5)), Some(10));
}

#[test]
fn resolves_read_depth_none_when_neither_derivable() {
    assert_eq!(resolve_read_depth(None, None, None, None), None);
    assert_eq!(resolve_read_depth(Some(30), None, None, Some(5)), None);
}
