//! Checks that a cache entry of another user is reported the same way at every endpoint:
//! 403 `variant_filter_owner_mismatch` (R-ERR-2, R-SEC-3). The entry of user A is created
//! through the real `/loadSnvData` path; only the host database is replaced.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ filter, get_cache, load, plugin_with_fake_database };

const SESSION: &str = "session-shared";

#[test]
fn the_owner_can_load_read_and_filter_its_own_cache() {
    let plugin = plugin_with_fake_database();

    assert_eq!(load(&*plugin, "user-a", SESSION).expect("load succeeds").status, 200);
    assert_eq!(get_cache(&*plugin, "user-a", SESSION).expect("read succeeds").status, 200);
    assert_eq!(filter(&*plugin, "user-a", SESSION).expect("filter succeeds").status, 200);
}

#[test]
fn reading_the_cache_of_another_user_is_forbidden() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, "user-a", SESSION).expect("load succeeds");

    let error = get_cache(&*plugin, "user-b", SESSION).expect_err("must be refused");

    assert_eq!(error.status, 403);
    assert_eq!(error.code, "variant_filter_owner_mismatch");
}

#[test]
fn filtering_the_cache_of_another_user_is_forbidden() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, "user-a", SESSION).expect("load succeeds");

    let error = filter(&*plugin, "user-b", SESSION).expect_err("must be refused");

    assert_eq!(error.status, 403);
    assert_eq!(error.code, "variant_filter_owner_mismatch");
}

#[test]
fn a_missing_cache_stays_404_at_both_endpoints() {
    let plugin = plugin_with_fake_database();

    let read = get_cache(&*plugin, "user-a", "empty-session").expect_err("nothing cached");
    let filtered = filter(&*plugin, "user-a", "empty-session").expect_err("nothing cached");

    assert_eq!((read.status, read.code.as_str()), (404, "snv_cache_not_found"));
    assert_eq!((filtered.status, filtered.code.as_str()), (404, "snv_cache_not_found"));
}

#[test]
fn loading_under_the_session_of_another_user_is_forbidden_and_keeps_the_cache() {
    let plugin = plugin_with_fake_database();
    load(&*plugin, "user-a", SESSION).expect("load succeeds");

    let error = load(&*plugin, "user-b", SESSION).expect_err("must be refused");

    assert_eq!(error.status, 403);
    assert_eq!(error.code, "variant_filter_owner_mismatch");
    assert_eq!(get_cache(&*plugin, "user-a", SESSION).expect("owner still reads").status, 200);
}

