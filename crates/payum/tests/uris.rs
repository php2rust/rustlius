//! The addresses of the tokens, recorded by `oracle/record_payum_uris.php`.
//!
//! Upstream: none

use payum::security::uri::{decoded_path, with_query};
use php_class::prelude::*;
use serde_json::Value as Json;

fn recorded() -> Json {
    serde_json::from_str(include_str!("vectors/uris.json")).unwrap()
}

/// The result, or the class and the message of the exception.
fn result(result: Outcome) -> Json {
    match result {
        Ok(value) => value.text().unwrap().into(),
        Err(thrown) => serde_json::json!({
            "exception": thrown.class,
            "message": thrown.message.to_string_lossy(),
        }),
    }
}

#[test]
fn the_parameters_are_added_to_an_address() {
    let recorded = recorded();
    let cases = recorded["add"].as_array().unwrap();

    let found: Vec<Json> = cases
        .iter()
        .map(|case| {
            let query = php::unserialize(&[&Value::from(case["query"].as_str().unwrap())]);
            let query = query.unwrap().as_array().cloned().unwrap();
            result(with_query(case["uri"].as_str().unwrap(), &query))
        })
        .collect();

    let expected: Vec<Json> = cases.iter().map(|case| case["result"].clone()).collect();
    assert_eq!(expected, found);
}

#[test]
fn a_request_is_for_a_token_when_the_paths_are_the_same() {
    let recorded = recorded();
    let cases = recorded["valid"].as_array().unwrap();
    let path = |case: &Json, name| decoded_path(case[name].as_str().unwrap()).unwrap();

    let found: Vec<bool> = cases
        .iter()
        .map(|case| path(case, "request") == path(case, "token"))
        .collect();

    let expected: Vec<bool> = cases.iter().map(|case| case["result"] == true).collect();
    assert_eq!(expected, found);
}
