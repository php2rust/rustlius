//! `NumberFormatter` by its name, compared with PHP
//! (`oracle/record_number_formatter.php`).
//!
//! Upstream: none

use php_class::prelude::*;
use rstest::rstest;

#[rstest]
fn a_formatter_gives_the_same_as_in_php(
    #[values(
        "decimal",
        "german",
        "whole",
        "percent",
        "currency",
        "currency_german",
        "currency_yen",
        "pattern"
    )]
    name: &str,
) {
    symfony_objects::declare();
    let recorded: Value = include_str!("recorded/number_formatter.json").into();
    let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
    let case = recorded.item(&name.into()).unwrap();
    let part = |name: &str| case.item(&name.into()).unwrap();
    let list = |name: &str| -> Vec<Value> {
        let pairs = part(name).pairs().unwrap();
        pairs.into_iter().map(|(_, value)| value).collect()
    };
    let (given, arguments) = (list("constructor"), list("arguments"));
    let formatter = construct("NumberFormatter", &given.iter().collect::<Vec<_>>()).unwrap();

    let found = formatter
        .call(
            &part("method").text().unwrap(),
            &arguments.iter().collect::<Vec<_>>(),
        )
        .unwrap();

    assert_eq!(found, part("gives"));
}
