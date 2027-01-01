//! `PaymentGatewayMethodsProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Provider/PaymentGatewayMethodsProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Provider\PaymentGatewayMethodsProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Provider\PaymentGatewayMethodsProviderInterface"])
        .property("private array $methods")
        .property("private array $factoryAliases")
        .method(
            "__construct(array $methods, array $factoryAliases = [])",
            constructor,
        )
        .method("getMethods(string $gateway): array", get_methods)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("methods", args[0].clone())?;
    this.set("factoryAliases", args[1].clone())?;
    Ok(Value::Null)
}

/// `getMethods()`.
fn get_methods(this: &Value, args: &[Value]) -> Outcome {
    let mut gateway = args[0].clone();
    gateway = match this.get("factoryAliases")?.item(&gateway)? {
        Value::Null => gateway.clone(),
        value => value,
    };
    Ok(match this.get("methods")?.item(&gateway)? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
}
