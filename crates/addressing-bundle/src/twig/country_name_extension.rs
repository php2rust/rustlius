//! `CountryNameExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Twig/CountryNameExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Twig\CountryNameExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Addressing\Model\CountryInterface"])
        .method("getFilters(): array", get_filters)
        .method(
            "translateCountryIsoCode(\
                 CountryInterface|string|null $country, ?string $locale = null): string",
            translate_country_iso_code,
        )
        .register();
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFilter",
        &[
            &Value::from("sylius_country_name"),
            &Value::from(php_array![this.clone(), "translateCountryIsoCode"])
        ]
    )?]))
}

/// `translateCountryIsoCode()`.
fn translate_country_iso_code(_: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    let locale = &args[1];
    let mut country_name = Value::Null;
    let country_code = if country.is_a(r"Sylius\Component\Addressing\Model\CountryInterface") {
        country.call("getCode", &[])?
    } else {
        country.clone()
    };
    if country_code.is_null() {
        return Ok("".into());
    }
    match php::attempt(|| {
        country_name = intl::country(&[&country_code, locale])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Intl\Exception\MissingResourceException"],
            ) =>
        {
            return Ok(country_code);
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(country_name)
}
