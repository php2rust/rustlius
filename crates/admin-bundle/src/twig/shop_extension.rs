//! `ShopExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/ShopExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\ShopExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .property("private bool $isShopEnabled")
        .method("__construct(bool $isShopEnabled)", constructor)
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("isShopEnabled", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[&Value::from("is_shop_enabled"), &{
            let this = this.clone();
            php::declared_closure(CLASS, "(): bool", move |_| {
                let this = &this;
                this.get("isShopEnabled")
            })
        }]
    )?]))
}
