//! `AdminApiUriBasedSectionResolver`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/SectionResolver/AdminApiUriBasedSectionResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\SectionResolver\AdminApiUriBasedSectionResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\SectionResolver\UriBasedSectionResolverInterface"])
        .import(&[r"Sylius\Bundle\CoreBundle\SectionResolver\SectionInterface"])
        .property("private string $adminApiUriBeginning")
        .method("__construct(string $adminApiUriBeginning)", constructor)
        .method("getSection(string $uri): SectionInterface", get_section)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adminApiUriBeginning", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSection()`.
fn get_section(this: &Value, args: &[Value]) -> Outcome {
    let uri = &args[0];
    if php::str_starts_with(&[uri, &this.get("adminApiUriBeginning")?])?.is_truthy() {
        return construct(
            r"Sylius\Bundle\ApiBundle\SectionResolver\AdminApiSection",
            &[],
        );
    }
    Err(php::exception(
        r"Sylius\Bundle\CoreBundle\SectionResolver\SectionCannotBeResolvedException",
        &[],
    )?)
}
