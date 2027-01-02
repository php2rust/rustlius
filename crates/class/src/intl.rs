//! The names of countries, currencies and locales, as the models read them.

use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value};
use symfony_intl::{Countries, Currencies, Error, Languages, Locales};

use crate::{Outcome, Php, register_static_method};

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

/// `getNames($displayLocale)` of a class of names.
fn names(
    arguments: &[&Value],
    read: fn(Option<&str>) -> Result<PhpArray, Error>,
) -> Outcome {
    let locale = match arguments.first().copied() {
        None | Some(Value::Null) => None,
        Some(locale) => Some(locale.text()?),
    };
    read(locale.as_deref())
        .map(Value::from)
        .map_err(|error| Thrown::new(error.class(), error.to_string(), 0))
}

/// `Currencies::getSymbol($currency, $displayLocale)`.
fn currency_symbol(arguments: &[&Value]) -> Outcome {
    name("Currencies", "currency", arguments, Currencies::get_symbol)
}

/// `Locale::getRegion($locale)`.
fn region(arguments: &[&Value]) -> Outcome {
    let locale = arguments[0].text()?;
    let locale = locale.split(['@', '.']).next().unwrap_or_default();
    let mut parts = locale.split(['_', '-']).skip(1).peekable();
    parts.next_if(|part| is_script(part));
    let region = parts.next().filter(|part| is_region(part));
    let region = region.unwrap_or_default().to_ascii_uppercase();
    // ICU gives the code with two letters for one with three.
    Ok(Countries::get_alpha2_code(&region).unwrap_or(region).into())
}

fn is_script(part: &str) -> bool {
    part.len() == 4 && part.bytes().all(|byte| byte.is_ascii_alphabetic())
}

fn is_region(part: &str) -> bool {
    let is_letters = part.bytes().all(|byte| byte.is_ascii_alphabetic());
    let is_digits = part.bytes().all(|byte| byte.is_ascii_digit());
    (part.len() == 2 && is_letters) || (part.len() == 3 && (is_letters || is_digits))
}

/// Registers the static methods that code calls by the name of the class.
pub fn declare() {
    const COUNTRIES: &str = r"Symfony\Component\Intl\Countries";
    const CURRENCIES: &str = r"Symfony\Component\Intl\Currencies";
    const LANGUAGES: &str = r"Symfony\Component\Intl\Languages";
    const LOCALES: &str = r"Symfony\Component\Intl\Locales";
    register_static_method(COUNTRIES, "getName", country);
    register_static_method(COUNTRIES, "getNames", |arguments| {
        names(arguments, Countries::get_names)
    });
    register_static_method(CURRENCIES, "getName", currency);
    register_static_method(CURRENCIES, "getNames", |arguments| {
        names(arguments, Currencies::get_names)
    });
    register_static_method(CURRENCIES, "getSymbol", currency_symbol);
    register_static_method(LANGUAGES, "getName", language);
    register_static_method(LANGUAGES, "getNames", |arguments| {
        names(arguments, Languages::get_names)
    });
    register_static_method(LOCALES, "getName", locale);
    register_static_method(LOCALES, "getNames", |arguments| {
        names(arguments, Locales::get_names)
    });
    register_static_method("Locale", "getRegion", region);
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    use super::*;
    use crate::php;

    /// The calls of `oracle/record_intl.php`.
    #[rstest]
    #[case::regions("getRegion", region)]
    #[case::symbols("getSymbol", currency_symbol)]
    fn the_result_is_that_of_php(#[case] method: &str, #[case] call: fn(&[&Value]) -> Outcome) {
        let recorded: Value = include_str!("../tests/data/intl.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let cases = recorded.item(&method.into()).unwrap().pairs().unwrap();

        let differences: Vec<_> = cases
            .into_iter()
            .filter_map(|(_, case)| {
                let [arguments, expected] = [0, 1].map(|index| case.item(&index.into()).unwrap());
                let arguments = arguments.pairs().unwrap();
                let arguments: Vec<&Value> = arguments.iter().map(|(_, value)| value).collect();
                let found = call(&arguments).unwrap();
                (found != expected).then_some((case, found))
            })
            .collect();

        assert!(differences.is_empty(), "{differences:?}");
    }
}
