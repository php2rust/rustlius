//! `BundleLoadedCheckerExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Twig/BundleLoadedCheckerExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Twig\BundleLoadedCheckerExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .property("private array $listOfBundles")
        .method("__construct(array $listOfBundles)", constructor)
        .method("getFunctions(): array", get_functions)
        .method("isBundleLoaded(string $bundleName): bool", is_bundle_loaded)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("listOfBundles", args[0].clone())?;
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![construct(
        r"Twig\TwigFunction",
        &[
            &Value::from("sylius_bundle_loaded_checker"),
            &Value::from(php_array![this.clone(), "isBundleLoaded"])
        ]
    )?]))
}

/// `isBundleLoaded()`.
fn is_bundle_loaded(this: &Value, args: &[Value]) -> Outcome {
    let bundle_name = &args[0];
    php::array_key_exists(&[bundle_name, &this.get("listOfBundles")?])
}
