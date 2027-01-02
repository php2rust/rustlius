//! The classes of libraries that the shop makes, compared with PHP.
//!
//! Upstream: none

mod controller;
mod expression_language;
mod number_formatter;
mod parameter_bag;
mod token;

use std::collections::BTreeMap;

use rstest::rstest;
use symfony_objects::slug::slug;

/// What `Transliterator::transliterate()` gives in PHP
/// (`oracle/record_slugs.php`).
#[rstest]
fn the_slugs_are_those_of_php() {
    let recorded: BTreeMap<String, String> =
        serde_json::from_str(include_str!("recorded/slugs.json")).unwrap();
    let made: BTreeMap<String, String> = recorded
        .keys()
        .map(|text| (text.clone(), slug(text)))
        .collect();
    assert_eq!(made, recorded);
}
