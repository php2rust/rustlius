//! The names of countries, currencies and locales, as the models read them.

use php2rs_compatibility_tools::value::{Thrown, Value};
use symfony_intl::{Countries, Currencies, Error, Locales};

use crate::{Outcome, Php};

fn name(arguments: &[&Value], read: fn(&str, Option<&str>) -> Result<String, Error>) -> Outcome {
    let locale = match arguments.get(1).copied() {
        None | Some(Value::Null) => None,
        Some(locale) => Some(locale.text()?),
    };
    read(&arguments[0].text()?, locale.as_deref())
        .map(Value::from)
        .map_err(|error| Thrown::new(error.class(), error.to_string(), 0))
}

/// `Countries::getName($country, $displayLocale)`.
pub fn country(arguments: &[&Value]) -> Outcome {
    name(arguments, Countries::get_name)
}

/// `Currencies::getName($currency, $displayLocale)`.
pub fn currency(arguments: &[&Value]) -> Outcome {
    name(arguments, Currencies::get_name)
}

/// `Locales::getName($locale, $displayLocale)`.
pub fn locale(arguments: &[&Value]) -> Outcome {
    name(arguments, Locales::get_name)
}
