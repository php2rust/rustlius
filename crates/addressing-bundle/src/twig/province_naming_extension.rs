//! `ProvinceNamingExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Twig/ProvinceNamingExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Twig\ProvinceNamingExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Component\Addressing\Provider\ProvinceNamingProviderInterface"])
        .property("private ProvinceNamingProviderInterface $provinceNamingProvider")
        .method(
            "__construct(ProvinceNamingProviderInterface $provinceNamingProvider)",
            constructor,
        )
        .method("getFilters(): array", get_filters)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("provinceNamingProvider", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_province_name"),
                &Value::from(php_array![this.get("provinceNamingProvider")?, "getName"])
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("sylius_province_abbreviation"),
                &Value::from(php_array![
                    this.get("provinceNamingProvider")?,
                    "getAbbreviation"
                ])
            ]
        )?
    ]))
}
