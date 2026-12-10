//! Checks what the plugin asks the host database for when it loads SNV data: one query that
//! hands over the chosen (patient, analysis) pairs and reads only the `payload` column.

#[path = "../../helpers/fake_host.rs"]
mod fake_host;

use fake_host::{ last_database_request, load_selections, plugin_with_fake_database };
use PluginContracts::DatabaseContracts::{
    DatabaseRequest, DatabaseType, DatabaseValue, ResultColumn,
};
use uuid::Uuid;

#[test]
fn the_load_asks_the_host_only_for_the_payload_of_the_chosen_analyses() {
    let plugin = plugin_with_fake_database();
    let pairs = [(Uuid::from_u128(7), Uuid::from_u128(71)), (Uuid::from_u128(3), Uuid::from_u128(31))];

    // The fixture holds other patients, so the load itself may fail; the request is what counts.
    let _ = load_selections(&*plugin, "user", "session", &pairs);

    let DatabaseRequest::Query(query) = last_database_request().expect("the plugin queried the host")
    else {
        panic!("the load must send a query, not an execute request");
    };
    // One text parameter holding the JSON array of the pairs, in the order of the request.
    assert_eq!(query.parameters.len(), 1);
    let DatabaseValue::Text(text) = &query.parameters[0].value else {
        panic!("the pairs must be bound as JSON text");
    };
    let bound: serde_json::Value = serde_json::from_str(text).expect("the parameter is JSON");
    assert_eq!(
        bound,
        serde_json::json!([
            { "patient_id": pairs[0].0, "analysis_id": pairs[0].1 },
            { "patient_id": pairs[1].0, "analysis_id": pairs[1].1 },
        ])
    );
    assert_eq!(query.columns, vec![ResultColumn::new("payload", DatabaseType::Text)]);
    assert_eq!(query.statement, include_str!("../../../sql/snv_loaded.sql"));
}
