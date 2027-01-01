//! `ThemeAuthorFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Factory/ThemeAuthorFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Factory\ThemeAuthorFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Factory\ThemeAuthorFactoryInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeAuthor"])
        .method(
            "createFromArray(array $data): ThemeAuthor",
            create_from_array,
        )
        .register();
}

/// `createFromArray()`.
fn create_from_array(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    let author = construct(r"Sylius\Bundle\ThemeBundle\Model\ThemeAuthor", &[])?;
    author.call("setName", &[&data.item(&Value::from("name"))?])?;
    author.call("setEmail", &[&data.item(&Value::from("email"))?])?;
    author.call("setHomepage", &[&data.item(&Value::from("homepage"))?])?;
    author.call("setRole", &[&data.item(&Value::from("role"))?])?;
    Ok(author)
}
