//! Checks what the plugin asks the host database for when it loads SNV data: one query that
//! hands over the requested patient IDs and reads only the `payload` column.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ last_database_request, load_patients, plugin_with_fake_database };
use PluginContracts::DatabaseContracts::{
    DatabaseParameter, DatabaseRequest, DatabaseType, DatabaseValue, ResultColumn,
};
use uuid::Uuid;

#[test]
fn the_load_asks_the_host_only_for_the_payload_of_the_requested_patients() {
    let plugin = plugin_with_fake_database();
    let patients = [Uuid::from_u128(7), Uuid::from_u128(3)];

    // The fixture holds other patients, so the load itself may fail; the request is what counts.
    let _ = load_patients(&*plugin, "user", "session", &patients);

    let DatabaseRequest::Query(query) = last_database_request().expect("the plugin queried the host")
    else {
        panic!("the load must send a query, not an execute request");
    };
    let expected_ids = serde_json::to_string(&patients).expect("ids serialize");
    assert_eq!(
        query.parameters,
        vec![DatabaseParameter::new(DatabaseValue::Text(expected_ids))]
    );
    assert_eq!(query.columns, vec![ResultColumn::new("payload", DatabaseType::Text)]);
    assert_eq!(query.statement, include_str!("../../../sql/snv_loaded.sql"));
}
