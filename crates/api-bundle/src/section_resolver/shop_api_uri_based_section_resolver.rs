//! `ShopApiUriBasedSectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver/ShopApiUriBasedSectionResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiUriBasedSectionResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\UriBasedSectionResolverInterface"])
        .import(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionInterface"])
        .property("private string $shopApiUriBeginning")
        .property("private string $shopApiOrdersResourceUri")
        .method(
            "__construct(string $shopApiUriBeginning, string $shopApiOrdersResourceUri)",
            constructor,
        )
        .method("getSection(string $uri): SectionInterface", get_section)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopApiUriBeginning", args[0].clone())?;
    this.set("shopApiOrdersResourceUri", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSection()`.
fn get_section(this: &Value, args: &[Value]) -> Outcome {
    let uri = &args[0];
    if !php::str_starts_with(&[uri, &this.get("shopApiUriBeginning")?])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Bundle\CoreBundle\SectionResolver\SectionCannotBeResolvedException",
            &[],
        )?);
    }
    if php::str_contains(&[uri, &this.get("shopApiOrdersResourceUri")?])?.is_truthy() {
        return construct(
            r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiOrdersSubSection",
            &[],
        );
    }
    construct(
        r"Sylius\Bundle\ApiBundle\SectionResolver\ShopApiSection",
        &[],
    )
}
