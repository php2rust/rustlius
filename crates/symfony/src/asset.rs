//! `Package` and `PathPackage`, which the package of the themes extends.
//!
//! Upstream: symfony/asset Package.php PathPackage.php

use php_class::prelude::*;

const PACKAGE: &str = r"Symfony\Component\Asset\Package";
const CONTEXT: &str = r"Symfony\Component\Asset\Context\ContextInterface";
const STRATEGY: &str = r"Symfony\Component\Asset\VersionStrategy\VersionStrategyInterface";

/// Registers the classes.
pub fn declare() {
    Class::new(PACKAGE)
        .implements(&[r"Symfony\Component\Asset\PackageInterface"])
        .import(&[CONTEXT, STRATEGY])
        .property("private ?ContextInterface $context")
        .property("private VersionStrategyInterface $versionStrategy")
        .method(
            "__construct(VersionStrategyInterface $versionStrategy, ?ContextInterface $context = null)",
            |this, args| {
                this.set("versionStrategy", args[0].clone())?;
                this.set("context", args[1].clone())?;
                Ok(Value::Null)
            },
        )
        .method("getVersion(string $path): string", |this, args| {
            this.get("versionStrategy")?.call("getVersion", &[&args[0]])
        })
        .method("getUrl(string $path): string", |this, args| {
            if this.call("isAbsoluteUrl", &[&args[0]])?.is_truthy() {
                return Ok(args[0].clone());
            }
            this.get("versionStrategy")?
                .call("applyVersion", &[&args[0]])
        })
        .getter("getContext(): ?ContextInterface", "context")
        .getter("getVersionStrategy(): VersionStrategyInterface", "versionStrategy")
        .method("isAbsoluteUrl(string $url): bool", |_, args| {
            // The file has no `strict_types`, so PHP makes a bool of the answer.
            let found = php::preg_match(&[
                &Value::from("#^(?:data:|(?:[a-z][a-z0-9+.-]*:)?//)#i"),
                &args[0],
            ])?;
            Ok(found.is_truthy().into())
        })
        .register();
    Class::new(r"Symfony\Component\Asset\PathPackage")
        .extends(PACKAGE)
        .import(&[CONTEXT, STRATEGY])
        .property("private string $basePath")
        .method(
            "__construct(string $basePath, VersionStrategyInterface $versionStrategy, \
             ?ContextInterface $context = null)",
            constructor,
        )
        .method("getUrl(string $path): string", get_url)
        .method("getBasePath(): string", |this, _| {
            let context = this.call("getContext", &[])?;
            let base_path = if context.is_null() {
                Value::from("")
            } else {
                context.call("getBasePath", &[])?
            };
            php::concat(&[&base_path, &this.get("basePath")?])
        })
        .register();
}

/// `PathPackage::__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.call_of(PACKAGE, "__construct", &[&args[1], &args[2]])?;
    let slash = Value::from("/");
    let base_path = if same(&args[0], &Value::from("")) {
        slash
    } else {
        let start = if same(&args[0].item(&Value::from(0))?, &slash) {
            ""
        } else {
            "/"
        };
        let given = php::rtrim(&[&args[0], &slash])?;
        php::concat(&[&Value::from(start), &given, &slash])?
    };
    this.set("basePath", base_path)?;
    Ok(Value::Null)
}

/// `PathPackage::getUrl()`.
fn get_url(this: &Value, args: &[Value]) -> Outcome {
    let versioned_path = this.call_of(PACKAGE, "getUrl", &[&args[0]])?;
    let slash = Value::from("/");
    if this.call("isAbsoluteUrl", &[&versioned_path])?.is_truthy()
        || versioned_path.is_truthy() && same(&slash, &versioned_path.item(&Value::from(0))?)
    {
        return Ok(versioned_path);
    }
    php::concat(&[
        &this.call("getBasePath", &[])?,
        &php::ltrim(&[&versioned_path, &slash])?,
    ])
}
