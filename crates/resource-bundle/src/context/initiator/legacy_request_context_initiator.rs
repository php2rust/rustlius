//! `LegacyRequestContextInitiator`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Context/Initiator/LegacyRequestContextInitiator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ResourceBundle\Context\Initiator\LegacyRequestContextInitiator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Context\Initiator\RequestContextInitiatorInterface"])
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfigurationFactoryInterface",
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Context\Initiator\RequestContextInitiatorInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolverInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private RegistryInterface $resourceRegistry")
        .property("private RequestConfigurationFactoryInterface $requestConfigurationFactory")
        .property("private RequestContextInitiatorInterface $decorated")
        .property("private ?VarsResolverInterface $varsResolver")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, RequestConfigurationFactoryInterface \
                 $requestConfigurationFactory, RequestContextInitiatorInterface $decorated, \
                 ?VarsResolverInterface $varsResolver = null)",
            constructor,
        )
        .method(
            "initializeContext(Request $request): Context",
            initialize_context,
        )
        .method("private resolveVars(array $vars): array", resolve_vars)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("requestConfigurationFactory", args[1].clone())?;
    this.set("decorated", args[2].clone())?;
    this.set("varsResolver", args[3].clone())?;
    let vars_resolver = &args[3];
    if vars_resolver.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.14"),
            &Value::from(
                "Not passing an instance of \"%s\" as the fourth constructor argument for \
                 \"%s\" is deprecated and will not be supported in 2.0.",
            ),
            &Value::from(r"Sylius\Resource\Symfony\ExpressionLanguage\VarsResolverInterface"),
            &Value::from(
                r"Sylius\Bundle\ResourceBundle\Context\Initiator\LegacyRequestContextInitiator",
            ),
        ])?;
    }
    Ok(Value::Null)
}

/// `initializeContext()`.
fn initialize_context(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let metadata;
    let context = this
        .get("decorated")?
        .call("initializeContext", &[request])?;
    let attributes = request
        .get("attributes")?
        .call("all", &[&Value::from("_sylius")])?;
    if same(&Value::from(PhpArray::new()), &attributes) {
        return Ok(context);
    }
    let resource = attributes.item(&Value::from("resource"))?;
    if resource.is_null() {
        return Ok(context);
    }
    if php::str_contains(&[&resource, &Value::from(".")])?.is_truthy() {
        metadata = this.get("resourceRegistry")?.call("get", &[&resource])?;
    } else {
        metadata = this
            .get("resourceRegistry")?
            .call("getByClass", &[&resource])?;
    }
    let configuration = this
        .get("requestConfigurationFactory")?
        .call("create", &[&metadata, request])?;
    let configuration_vars = this.call("resolveVars", &[&configuration.call("getVars", &[])?])?;
    configuration
        .call("getParameters", &[])?
        .call("set", &[&Value::from("vars"), &configuration_vars])?;
    context.call(
        "with",
        &[
            &construct(
                r"Sylius\Resource\Context\Option\MetadataOption",
                &[&metadata],
            )?,
            &construct(
                r"Sylius\Bundle\ResourceBundle\Context\Option\RequestConfigurationOption",
                &[&configuration],
            )?,
        ],
    )
}

/// `resolveVars()`.
fn resolve_vars(this: &Value, args: &[Value]) -> Outcome {
    let vars = &args[0];
    if this.get("varsResolver")?.is_null() {
        return Ok(vars.clone());
    }
    this.get("varsResolver")?.call("resolve", &[vars])
}
