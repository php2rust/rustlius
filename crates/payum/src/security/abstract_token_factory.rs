//! `AbstractTokenFactory`.
//!
//! Upstream: payum/core/Payum/Core/Security/AbstractTokenFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\AbstractTokenFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Payum\Core\Security\TokenFactoryInterface"])
        .import(&[
            r"League\Uri\Http",
            r"Payum\Core\Registry\StorageRegistryInterface",
            r"Payum\Core\Storage\StorageInterface",
        ])
        .property("protected $tokenStorage")
        .property("protected $storageRegistry")
        .method(
            "__construct(\
                 StorageInterface $tokenStorage, StorageRegistryInterface $storageRegistry)",
            constructor,
        )
        .method(
            "createToken(\
                 $gatewayName, $model, $targetPath, array $targetParameters = [], $afterPath = \
                 null, array $afterParameters = [])",
            create_token,
        )
        .method(
            "protected addQueryToUri(Http $uri, array $query)",
            add_query_to_uri,
        )
        .method(
            "protected generateUrl($path, array $parameters = [])",
            |_, _| {
                Err(php::abstract_method(
                    r"Payum\Core\Security\AbstractTokenFactory",
                    "generateUrl",
                ))
            },
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let storage_registry = &args[1];
    this.set("tokenStorage", token_storage.clone())?;
    this.set("storageRegistry", storage_registry.clone())?;
    Ok(Value::Null)
}

/// `createToken()`.
fn create_token(this: &Value, args: &[Value]) -> Outcome {
    let gateway_name = &args[0];
    let model = &args[1];
    let target_path = &args[2];
    let mut target_parameters = args[3].clone();
    let after_path = &args[4];
    let after_parameters = &args[5];
    let token = this.get("tokenStorage")?.call("create", &[])?;
    token.call(
        "setHash",
        &[&match token.call("getHash", &[])? {
            value if value.is_truthy() => value,
            _ => crate::random::generate_token()?,
        }],
    )?;
    target_parameters = php::array_replace(&[
        &Value::from(php_array!["payum_token" => token.call("getHash", &[])?]),
        &target_parameters,
    ])?;
    token.call("setGatewayName", &[gateway_name])?;
    if model.is_a(r"Payum\Core\Storage\IdentityInterface") {
        token.call("setDetails", &[model])?;
    } else if !model.is_null() {
        token.call(
            "setDetails",
            &[&this
                .get("storageRegistry")?
                .call("getStorage", &[model])?
                .call("identify", &[model])?],
        )?;
    }
    if same(
        &Value::from(0),
        &php::strpos(&[target_path, &Value::from("http")])?,
    ) {
        let mut target_uri =
            if php::method_exists(&[&Value::from(r"League\Uri\Http"), &Value::from("new")])?
                .is_truthy()
            {
                call_static(r"League\Uri\Http", "new", &[target_path])?
            } else {
                call_static(r"League\Uri\Http", "createFromString", &[target_path])?
            };
        target_uri = this.call("addQueryToUri", &[&target_uri, &target_parameters])?;
        token.call("setTargetUrl", &[&php::strval(&target_uri)?])?;
    } else {
        token.call(
            "setTargetUrl",
            &[&this.call("generateUrl", &[target_path, &target_parameters])?],
        )?;
    }
    if after_path.is_truthy()
        && same(
            &Value::from(0),
            &php::strpos(&[after_path, &Value::from("http")])?,
        )
    {
        let mut after_uri =
            if php::method_exists(&[&Value::from(r"League\Uri\Http"), &Value::from("new")])?
                .is_truthy()
            {
                call_static(r"League\Uri\Http", "new", &[after_path])?
            } else {
                call_static(r"League\Uri\Http", "createFromString", &[after_path])?
            };
        after_uri = this.call("addQueryToUri", &[&after_uri, after_parameters])?;
        token.call("setAfterUrl", &[&php::strval(&after_uri)?])?;
    } else if after_path.is_truthy() {
        token.call(
            "setAfterUrl",
            &[&this.call("generateUrl", &[after_path, after_parameters])?],
        )?;
    }
    this.get("tokenStorage")?.call("update", &[&token])?;
    Ok(token)
}

/// `addQueryToUri()`.
fn add_query_to_uri(_: &Value, args: &[Value]) -> Outcome {
    let uri = &args[0];
    let mut query = args[1].clone();
    let mut params = Value::Null;
    let uri_query = (if php::method_exists(&[
        &Value::from(r"League\Uri\Components\Query"),
        &Value::from("fromUri"),
    ])?
    .is_truthy()
    {
        call_static(r"League\Uri\Components\Query", "fromUri", &[uri])?
    } else {
        call_static(r"League\Uri\Components\Query", "createFromUri", &[uri])?
    })
    .call("withoutEmptyPairs", &[])?;
    query = php::array_replace(&[
        &if php::method_exists(&[&uri_query, &Value::from("parameters")])?.is_truthy() {
            uri_query.call("parameters", &[])?
        } else {
            uri_query.call("params", &[])?
        },
        &query,
    ])?;
    if php::method_exists(&[
        &Value::from(r"League\Uri\Components\Query"),
        &Value::from("fromVariable"),
    ])?
    .is_truthy()
    {
        params = php::strval(&call_static(
            r"League\Uri\Components\Query",
            "fromVariable",
            &[&query],
        )?)?;
    } else {
        params = php::strval(&call_static(
            r"League\Uri\Components\Query",
            "createFromParams",
            &[&query],
        )?)?;
    }
    uri.call("withQuery", &[&params])
}
