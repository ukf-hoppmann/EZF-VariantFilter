//! Decoding of the table query from the query string of a table page request.
use base64::{ Engine, engine::general_purpose::{ STANDARD, STANDARD_NO_PAD, URL_SAFE_NO_PAD } };
use serde_json::json;
use VariantFilter::{ Api::table_request::decode_table_query, Domain::VariantFilterError };

fn query_json() -> String {
    json!({
        "tablefilterquery": {
            "type": "object",
            "properties": {
                "sorting": { "type": "name", "column": ["general", "hugo_symbol"], "order": "asc" },
                "filtering": { "type": "object", "description": "", "conjunctions": [], "columns": [
                    { "type": "name", "table": "patients", "pivot": ["general", "hugo_symbol"], "expression": "contains+BRCA" }] },
                "startrow": { "type": "integer", "description": "", "minimum": 101 },
                "endrow": { "type": "integer", "description": "", "maximum": 200 }
            },
            "required": []
        }
    }).to_string()
}

fn assert_is_the_query(raw_query: &str) {
    let root = decode_table_query(Some(raw_query)).expect("the query decodes");
    let properties = root.tablefilterquery.properties;
    assert_eq!(properties.sorting.expect("a sort").column, vec!["general".to_owned(), "hugo_symbol".to_owned()]);
    assert_eq!(properties.filtering.expect("filters").columns[0].expression, "contains+BRCA");
    assert_eq!(properties.startrow.expect("start").minimum, 101);
    assert_eq!(properties.endrow.expect("end").maximum, 200);
}

fn invalid(raw_query: &str) {
    match decode_table_query(Some(raw_query)) {
        Err(VariantFilterError::InvalidTableQuery { .. }) => {}
        other => panic!("expected InvalidTableQuery for {raw_query:?}, got {other:?}"),
    }
}

#[test]
fn no_filter_parameter_or_an_empty_one_asks_for_the_first_page_without_filter_and_sort() {
    for raw_query in [None, Some(""), Some("table=patients"), Some("table=patients&filter=")] {
        let root = decode_table_query(raw_query).expect("a default query");
        let properties = root.tablefilterquery.properties;
        assert!(properties.sorting.is_none() && properties.filtering.is_none());
        assert!(properties.startrow.is_none() && properties.endrow.is_none());
    }
}

#[test]
fn the_base64_filter_parameter_is_decoded_among_other_parameters() {
    let encoded = STANDARD.encode(query_json());
    assert_is_the_query(&format!("filter={encoded}"));
    assert_is_the_query(&format!("table=patients&filter={encoded}"));
    assert_is_the_query(&format!("table=patients&pid=3&filter={encoded}&other=1"));
}

#[test]
fn the_transport_may_have_changed_the_encoding() {
    let json = query_json();
    // Percent-encoded characters.
    let percent: String = STANDARD
        .encode(&json)
        .replace('+', "%2B")
        .replace('/', "%2F")
        .replace('=', "%3D");
    assert_is_the_query(&format!("filter={percent}"));
    // A `+` that was read as a space.
    assert_is_the_query(&format!("filter={}", STANDARD.encode(&json).replace('+', " ")));
    // The URL-safe alphabet and no padding.
    assert_is_the_query(&format!("filter={}", URL_SAFE_NO_PAD.encode(&json)));
    assert_is_the_query(&format!("filter={}", STANDARD_NO_PAD.encode(&json)));
}

#[test]
fn text_that_btoa_wrote_as_latin_1_is_read_as_latin_1() {
    let json = json!({ "tablefilterquery": { "properties": { "filtering": { "columns": [
        { "pivot": ["general", "hugo_symbol"], "expression": "equals+Größe" }] } } } }).to_string();
    // `btoa` writes every character as one byte: "ö" is 0xF6, not the two UTF-8 bytes.
    let latin_1: Vec<u8> = json.chars().map(|character| character as u8).collect();
    let root = decode_table_query(Some(&format!("filter={}", STANDARD.encode(latin_1)))).expect("decodes");
    let columns = root.tablefilterquery.properties.filtering.expect("filters").columns;
    assert_eq!(columns[0].expression, "equals+Größe");
}

#[test]
fn a_parameter_that_is_not_a_table_query_is_invalid() {
    invalid("filter=!!!not-base64!!!");
    invalid(&format!("filter={}", STANDARD.encode("not json")));
    invalid(&format!("filter={}", STANDARD.encode("{\"something\":1}")));
    invalid(&format!("filter={}", STANDARD.encode("{\"tablefilterquery\":{\"properties\":{\"startrow\":{\"minimum\":\"x\"}}}}")));
}
