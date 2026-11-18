//! Decoding of the table query of a table page request.
//!
//! `ezf-ui` sends the table query as the `filter` parameter of the query string: the JSON
//! `{"tablefilterquery": ...}` written with `JSON.stringify` and encoded with `window.btoa`
//! (base64), without URL encoding, next to other parameters such as `table=...` that this
//! endpoint ignores. The decoder is forgiving about the transport: it accepts percent-encoded
//! values, a space where a `+` was turned into one, the URL-safe alphabet, and missing padding.
//! `btoa` can only encode Latin-1 text, so JSON that is not valid UTF-8 is read as Latin-1. A
//! request without a `filter` parameter, or with an empty one, asks for the first page without
//! filter and sort.
use crate::Domain::{
    SnvFilter::{ TableFilterQuery, TableFilterRoot, TableProperties },
    VariantFilterError,
};
use base64::{ Engine, engine::general_purpose::STANDARD_NO_PAD };

fn invalid(detail: impl Into<String>) -> VariantFilterError {
    VariantFilterError::InvalidTableQuery { detail: detail.into() }
}

/// The table query of a request with the given raw query string.
pub fn decode_table_query(raw_query: Option<&str>) -> Result<TableFilterRoot, VariantFilterError> {
    let value = raw_query
        .into_iter()
        .flat_map(|query| query.split('&'))
        .filter_map(|part| part.split_once('='))
        .find(|(key, _)| *key == "filter")
        .map(|(_, value)| value)
        .filter(|value| !value.is_empty());
    let Some(value) = value else {
        return Ok(TableFilterRoot {
            tablefilterquery: TableFilterQuery { properties: TableProperties::default() },
        });
    };

    let bytes: Vec<u8> = percent_decode(value)
        .into_iter()
        .filter_map(|byte| {
            match byte {
                b' ' => Some(b'+'),
                b'-' => Some(b'+'),
                b'_' => Some(b'/'),
                b'=' | b'\r' | b'\n' => None,
                other => Some(other),
            }
        })
        .collect();
    let json_bytes = STANDARD_NO_PAD
        .decode(bytes)
        .map_err(|_| invalid("the filter parameter is not valid base64"))?;
    // `btoa` writes Latin-1: if the bytes are not UTF-8, every byte is one character.
    let json = String::from_utf8(json_bytes).unwrap_or_else(|error|
        error
            .into_bytes()
            .into_iter()
            .map(char::from)
            .collect()
    );

    serde_json::from_str(&json).map_err(|error| {
        invalid(
            format!(
                "the filter parameter is not a table query of the expected shape (line {}, column {})",
                error.line(),
                error.column()
            )
        )
    })
}

/// Replaces every `%HH` by its byte; text that is not a valid escape stays as it is.
fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let high = (bytes[index + 1] as char).to_digit(16);
            let low = (bytes[index + 2] as char).to_digit(16);
            if let (Some(high), Some(low)) = (high, low) {
                decoded.push((high * 16 + low) as u8);
                index += 3;
                continue;
            }
        }
        decoded.push(bytes[index]);
        index += 1;
    }
    decoded
}
