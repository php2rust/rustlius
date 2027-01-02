//! `TokenFactoryBuilder`.
//!
//! Upstream: payum/payum-bundle/Builder/TokenFactoryBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Builder\TokenFactoryBuilder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Security\TokenFactoryInterface",
            r"Payum\Core\Storage\StorageInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("private UrlGeneratorInterface $urlGenerator")
        .setter(
            "__construct(UrlGeneratorInterface $urlGenerator)",
            "urlGenerator",
        )
        .method("__invoke(...$arguments): TokenFactoryInterface", invoke)
        .method(
            "build(\
                 StorageInterface $tokenStorage, StorageRegistryInterface $storageRegistry): \
                 TokenFactoryInterface",
            build,
        )
        .register();
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    this.call("build", &args.iter().collect::<Vec<_>>())
}

/// `build()`.
fn build(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let storage_registry = &args[1];
    construct(
        r"Payum\Bundle\PayumBundle\Security\TokenFactory",
        &[token_storage, storage_registry, &this.get("urlGenerator")?],
    )
}
