//! `TwigFactory`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Twig/TwigFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Twig\TwigFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method("static createGenericPaths()", create_generic_paths)
        .method("static createGeneric()", create_generic)
        .method(
            "static guessViewsPath($gatewayFactoryOrRootClass)",
            guess_views_path,
        )
        .register();
}

/// `createGenericPaths()`.
fn create_generic_paths(this: &Value, _: &[Value]) -> Outcome {
    php::array_flip(&[&php::array_filter(&[&Value::from(
        php_array!["PayumCore" => this.call("guessViewsPath", &[&Value::from(r"Payum\Core\Gateway")])?, "PayumStripe" => this.call("guessViewsPath", &[&Value::from(r"Payum\Stripe\StripeJsGatewayFactory")])?, "PayumKlarnaCheckout" => this.call("guessViewsPath", &[&Value::from(r"Payum\Klarna\Checkout\KlarnaCheckoutGatewayFactory")])?, "PayumSymfonyBridge" => this.call("guessViewsPath", &[&Value::from(r"Payum\Core\Bridge\Symfony\ReplyToSymfonyResponseConverter")])?],
    )])?])
}

/// `createGeneric()`.
fn create_generic(this: &Value, _: &[Value]) -> Outcome {
    let loader = construct(r"Twig\Loader\FilesystemLoader", &[])?;
    for (path, namespace) in this.call("createGenericPaths", &[])?.pairs()? {
        loader.call("addPath", &[&path, &namespace])?;
    }
    construct(r"Twig\Environment", &[&loader])
}

/// `guessViewsPath()`.
fn guess_views_path(_: &Value, args: &[Value]) -> Outcome {
    let gateway_factory_or_root_class = &args[0];
    if loose(
        &Value::from(false),
        &php::class_exists(&[gateway_factory_or_root_class])?,
    ) {
        return Ok(Value::Null);
    }
    let rc = construct("ReflectionClass", &[gateway_factory_or_root_class])?;
    php::concat(&[
        &php::dirname(&[&rc.call("getFileName", &[])?])?,
        &Value::from("/Resources/views"),
    ])
}
