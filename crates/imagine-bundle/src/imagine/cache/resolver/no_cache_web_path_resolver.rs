//! `NoCacheWebPathResolver`.
//!
//! Upstream: liip/imagine-bundle/Imagine/Cache/Resolver/NoCacheWebPathResolver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Liip\ImagineBundle\Imagine\Cache\Resolver\NoCacheWebPathResolver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Liip\ImagineBundle\Imagine\Cache\Resolver\ResolverInterface"])
        .import(&[
            r"Liip\ImagineBundle\Binary\BinaryInterface",
            r"Symfony\Component\Routing\RequestContext",
        ])
        .property("private $requestContext")
        .setter(
            "__construct(RequestContext $requestContext)",
            "requestContext",
        )
        .method("isStored($path, $filter)", is_stored)
        .method("resolve($path, $filter)", resolve)
        .method(
            "store(BinaryInterface $binary, $path, $filter): void",
            store,
        )
        .method("remove(array $paths, array $filters): void", remove)
        .register();
}

/// `isStored()`.
fn is_stored(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}

/// `resolve()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn resolve(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    let mut port = "".into();
    if same(
        &Value::from("https"),
        &this.get("requestContext")?.call("getScheme", &[])?,
    ) && !same(
        &Value::from(443),
        &this.get("requestContext")?.call("getHttpsPort", &[])?,
    ) {
        port = php::concat(&[
            &Value::from(":"),
            &this.get("requestContext")?.call("getHttpsPort", &[])?,
        ])?;
    }
    if same(
        &Value::from("http"),
        &this.get("requestContext")?.call("getScheme", &[])?,
    ) && !same(
        &Value::from(80),
        &this.get("requestContext")?.call("getHttpPort", &[])?,
    ) {
        port = php::concat(&[
            &Value::from(":"),
            &this.get("requestContext")?.call("getHttpPort", &[])?,
        ])?;
    }
    php::sprintf(&[
        &Value::from("%s://%s%s/%s"),
        &this.get("requestContext")?.call("getScheme", &[])?,
        &this.get("requestContext")?.call("getHost", &[])?,
        &port,
        &php::ltrim(&[
            &call_static(
                r"Liip\ImagineBundle\Imagine\Cache\Helper\PathHelper",
                "filePathToUrlPath",
                &[path],
            )?,
            &Value::from("/"),
        ])?,
    ])
}

/// `store()`.
fn store(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `remove()`.
fn remove(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
