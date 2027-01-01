//! `Transliterator::transliterate()` of behat/transliterator, from which the
//! shop makes the slugs of its products and its categories.
//!
//! This is no translation: the licence of that library (Artistic 1.0) does
//! not fit this repository. The crate `deunicode` gives the ASCII letters,
//! and `tests/recorded/slugs.json` has what PHP gives.
//!
//! Upstream: none

use deunicode::deunicode_char;
use php_class::register_static_method;

/// The name of the class.
const CLASS: &str = r"Behat\Transliterator\Transliterator";

/// Registers the method.
pub fn declare() {
    register_static_method(CLASS, "transliterate", |arguments| {
        let text = arguments.first().and_then(|text| text.to_php_string());
        let text = text.unwrap_or_default();
        Ok(slug(&text.to_string_lossy()).into())
    });
}

/// The slug of `text`: small ASCII letters and digits, with a `-` between
/// the words.
#[must_use]
pub fn slug(text: &str) -> String {
    let ascii: String = text.chars().map(ascii).collect();
    let mut slug = String::with_capacity(ascii.len());
    for character in ascii.chars().filter(|character| *character != '\'') {
        if character.is_ascii_alphanumeric() {
            slug.push(character.to_ascii_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.truncate(slug.trim_end_matches('-').len());
    slug
}

/// The ASCII text of `character`. PHP knows no character after the first
/// plane (emoji), and not the numero sign.
fn ascii(character: char) -> &'static str {
    match character {
        '№' | '\u{10000}'.. => "",
        character if character.is_whitespace() => " ",
        character => deunicode_char(character).unwrap_or_default(),
    }
}
