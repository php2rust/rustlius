//! `Payum`.
//!
//! Upstream: payum/core/Payum/Core/Payum.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Payum";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Registry\GatewayFactoryRegistryInterface",
            r"Payum\Core\Registry\GatewayRegistryInterface",
        ])
        .import(&[
            r"Payum\Core\Registry\RegistryInterface",
            r"Payum\Core\Security\GenericTokenFactoryInterface",
            r"Payum\Core\Security\HttpRequestVerifierInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .property("protected $registry")
        .property("protected $httpRequestVerifier")
        .property("protected $tokenFactory")
        .property("protected $tokenStorage")
        .method(
            "__construct(\
                 RegistryInterface $registry, HttpRequestVerifierInterface \
                 $httpRequestVerifier, GenericTokenFactoryInterface $tokenFactory, \
                 StorageInterface $tokenStorage)",
            constructor,
        )
        .method("getGatewayFactory($name)", get_gateway_factory)
        .method("getGatewayFactories()", get_gateway_factories)
        .method("getGateway($name)", get_gateway)
        .method("getGateways()", get_gateways)
        .method("getStorage($class)", get_storage)
        .method("getStorages()", get_storages)
        .getter("getHttpRequestVerifier()", "httpRequestVerifier")
        .getter("getTokenFactory()", "tokenFactory")
        .getter("getTokenStorage()", "tokenStorage")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let registry = &args[0];
    let http_request_verifier = &args[1];
    let token_factory = &args[2];
    let token_storage = &args[3];
    this.set("registry", registry.clone())?;
    this.set("httpRequestVerifier", http_request_verifier.clone())?;
    this.set("tokenFactory", token_factory.clone())?;
    this.set("tokenStorage", token_storage.clone())?;
    Ok(Value::Null)
}

/// `getGatewayFactory()`.
fn get_gateway_factory(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("registry")?.call("getGatewayFactory", &[name])
}

/// `getGatewayFactories()`.
fn get_gateway_factories(this: &Value, _: &[Value]) -> Outcome {
    this.get("registry")?.call("getGatewayFactories", &[])
}

/// `getGateway()`.
fn get_gateway(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.get("registry")?.call("getGateway", &[name])
}

/// `getGateways()`.
fn get_gateways(this: &Value, _: &[Value]) -> Outcome {
    this.get("registry")?.call("getGateways", &[])
}

/// `getStorage()`.
fn get_storage(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    this.get("registry")?.call("getStorage", &[class])
}

/// `getStorages()`.
fn get_storages(this: &Value, _: &[Value]) -> Outcome {
    this.get("registry")?.call("getStorages", &[])
}
