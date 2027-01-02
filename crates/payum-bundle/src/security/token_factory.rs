//! `TokenFactory`.
//!
//! Upstream: payum/payum-bundle/Security/TokenFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Security\TokenFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Security\AbstractTokenFactory")
        .import(&[
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Storage\StorageInterface",
            r"Symfony\Component\Routing\Generator\UrlGeneratorInterface",
        ])
        .property("protected UrlGeneratorInterface $urlGenerator")
        .method(
            "__construct(\
                 StorageInterface $tokenStorage, StorageRegistryInterface $storageRegistry, \
                 UrlGeneratorInterface $urlGenerator)",
            constructor,
        )
        .method(
            "protected generateUrl($path, array $parameters = []): string",
            generate_url,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let storage_registry = &args[1];
    let url_generator = &args[2];
    this.set("urlGenerator", url_generator.clone())?;
    this.call_of(
        r"Payum\Core\Security\AbstractTokenFactory",
        "__construct",
        &[token_storage, storage_registry],
    )?;
    Ok(Value::Null)
}

/// `generateUrl()`.
fn generate_url(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let parameters = &args[1];
    this.get("urlGenerator")?
        .call("generate", &[path, parameters, &Value::from(0)])
}
