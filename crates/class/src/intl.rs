//! The names of countries, currencies and locales, as the models read them.

use php2rs_compatibility_tools::value::{Thrown, Value};
use symfony_intl::{Countries, Currencies, Error, Languages, Locales};

use crate::{Outcome, Php};

fn name(
    class: &str,
    parameter: &str,
    arguments: &[&Value],
    read: fn(&str, Option<&str>) -> Result<String, Error>,
) -> Outcome {
    if !matches!(arguments[0], Value::String(_)) {
        return Err(Thrown::new(
            "TypeError",
            format!(
                "Symfony\\Component\\Intl\\{class}::getName(): Argument #1 (${parameter}) must be of type string, {} given",
                arguments[0].value_name()
            ),
            0,
        ));
    }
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
    name("Countries", "country", arguments, Countries::get_name)
}

/// `Currencies::getName($currency, $displayLocale)`.
pub fn currency(arguments: &[&Value]) -> Outcome {
    name("Currencies", "currency", arguments, Currencies::get_name)
}

/// `Locales::getName($locale, $displayLocale)`.
pub fn locale(arguments: &[&Value]) -> Outcome {
    name("Locales", "locale", arguments, Locales::get_name)
}

/// `Languages::getName($language, $displayLocale)`.
pub fn language(arguments: &[&Value]) -> Outcome {
    name("Languages", "language", arguments, Languages::get_name)
}
