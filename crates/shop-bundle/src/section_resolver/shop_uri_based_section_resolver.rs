//! `ShopUriBasedSectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/SectionResolver/ShopUriBasedSectionResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\SectionResolver\ShopUriBasedSectionResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\UriBasedSectionResolverInterface"])
        .import(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionInterface"])
        .property("private $shopCustomerAccountUri")
        .setter(
            "__construct(string $shopCustomerAccountUri = 'account')",
            "shopCustomerAccountUri",
        )
        .method("getSection(string $uri): SectionInterface", get_section)
        .register();
}

/// `getSection()`.
fn get_section(this: &Value, args: &[Value]) -> Outcome {
    let uri = &args[0];
    if !same(
        &php::strpos(&[uri, &this.get("shopCustomerAccountUri")?])?,
        &Value::from(false),
    ) {
        return construct(
            r"Sylius\Bundle\ShopBundle\SectionResolver\ShopCustomerAccountSubSection",
            &[],
        );
    }
    construct(r"Sylius\Bundle\ShopBundle\SectionResolver\ShopSection", &[])
}
