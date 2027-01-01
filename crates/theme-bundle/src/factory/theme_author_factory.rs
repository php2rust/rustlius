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
    author.call(
        "setName",
        &[&match data.item(&Value::from("name"))? {
            Value::Null => Value::Null,
            value => value,
        }],
    )?;
    author.call(
        "setEmail",
        &[&match data.item(&Value::from("email"))? {
            Value::Null => Value::Null,
            value => value,
        }],
    )?;
    author.call(
        "setHomepage",
        &[&match data.item(&Value::from("homepage"))? {
            Value::Null => Value::Null,
            value => value,
        }],
    )?;
    author.call(
        "setRole",
        &[&match data.item(&Value::from("role"))? {
            Value::Null => Value::Null,
            value => value,
        }],
    )?;
    Ok(author)
}
