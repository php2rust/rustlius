//! `ResourceMetadata`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/ResourceMetadata.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\ResourceMetadata";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private ?Operations $operations")
        .property("private ?string $alias")
        .property("private ?string $section")
        .property("private ?string $formType")
        .property("private ?string $templatesDir")
        .property("private ?string $routePrefix")
        .property("private ?string $routeCondition")
        .property("private ?string $name")
        .property("private ?string $pluralName")
        .property("private ?string $applicationName")
        .property("private ?string $identifier")
        .property("private ?array $normalizationContext")
        .property("private ?array $denormalizationContext")
        .property("private ?array $validationContext")
        .property("private ?string $class")
        .property("private string|false|null $driver")
        .property("private ?array $vars")
        .method(
            "__construct(\
                 ?string $alias = null, ?string $section = null, ?string $formType = null, \
                 ?string $templatesDir = null, ?string $routePrefix = null, ?string \
                 $routeCondition = null, ?string $name = null, ?string $pluralName = null, \
                 ?string $applicationName = null, ?string $identifier = null, ?array \
                 $normalizationContext = null, ?array $denormalizationContext = null, ?array \
                 $validationContext = null, ?string $class = null, string|false|null $driver = \
                 null, ?array $vars = null, ?array $operations = null)",
            constructor,
        )
        .getter("getClass(): ?string", "class")
        .method("withClass(string $class): self", with_class)
        .getter("getAlias(): ?string", "alias")
        .method("withAlias(string $alias): self", with_alias)
        .getter("getSection(): ?string", "section")
        .method("withSection(string $section): self", with_section)
        .getter("getFormType(): ?string", "formType")
        .method("withFormType(string $formType): self", with_form_type)
        .getter("getName(): ?string", "name")
        .method("withName(string $name): self", with_name)
        .getter("getPluralName(): ?string", "pluralName")
        .method("withPluralName(string $pluralName): self", with_plural_name)
        .getter("getApplicationName(): ?string", "applicationName")
        .method(
            "withApplicationName(string $applicationName): self",
            with_application_name,
        )
        .getter("getTemplatesDir(): ?string", "templatesDir")
        .method(
            "withTemplatesDir(string $templatesDir): self",
            with_templates_dir,
        )
        .getter("getRoutePrefix(): ?string", "routePrefix")
        .method(
            "withRoutePrefix(string $routePrefix): self",
            with_route_prefix,
        )
        .getter("getRouteCondition(): ?string", "routeCondition")
        .method(
            "withRouteCondition(?string $routeCondition): self",
            with_route_condition,
        )
        .getter("getIdentifier(): ?string", "identifier")
        .method("withIdentifier(string $identifier): self", with_identifier)
        .method("hasOperation(string $name): bool", has_operation)
        .method("getOperation(string $name): Operation", get_operation)
        .getter("getOperations(): ?Operations", "operations")
        .method(
            "withOperations(Operations $operations): self",
            with_operations,
        )
        .method("getRouteName(string $shortName): string", get_route_name)
        .getter("getNormalizationContext(): ?array", "normalizationContext")
        .method(
            "withNormalizationContext(?array $normalizationContext): self",
            with_normalization_context,
        )
        .getter(
            "getDenormalizationContext(): ?array",
            "denormalizationContext",
        )
        .method(
            "withDenormalizationContext(?array $denormalizationContext): self",
            with_denormalization_context,
        )
        .getter("getValidationContext(): ?array", "validationContext")
        .method(
            "withValidationContext(?array $validationContext): self",
            with_validation_context,
        )
        .getter("getDriver(): false|string|null", "driver")
        .method("withDriver(false|string $driver): self", with_driver)
        .getter("getVars(): ?array", "vars")
        .method("withVars(array $vars): self", with_vars)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("alias", args[0].clone())?;
    this.set("section", args[1].clone())?;
    this.set("formType", args[2].clone())?;
    this.set("templatesDir", args[3].clone())?;
    this.set("routePrefix", args[4].clone())?;
    this.set("routeCondition", args[5].clone())?;
    this.set("name", args[6].clone())?;
    this.set("pluralName", args[7].clone())?;
    this.set("applicationName", args[8].clone())?;
    this.set("identifier", args[9].clone())?;
    this.set("normalizationContext", args[10].clone())?;
    this.set("denormalizationContext", args[11].clone())?;
    this.set("validationContext", args[12].clone())?;
    this.set("class", args[13].clone())?;
    this.set("driver", args[14].clone())?;
    this.set("vars", args[15].clone())?;
    let operations = &args[16];
    this.set(
        "operations",
        if operations.is_null() {
            Value::Null
        } else {
            construct(r"Sylius\Resource\Metadata\Operations", &[operations])?
        },
    )?;
    Ok(Value::Null)
}

/// `withClass()`.
fn with_class(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    let self_ = php::clone(this)?;
    self_.set("class", class.clone())?;
    Ok(self_)
}

/// `withAlias()`.
fn with_alias(this: &Value, args: &[Value]) -> Outcome {
    let alias = &args[0];
    let self_ = php::clone(this)?;
    self_.set("alias", alias.clone())?;
    Ok(self_)
}

/// `withSection()`.
fn with_section(this: &Value, args: &[Value]) -> Outcome {
    let section = &args[0];
    let self_ = php::clone(this)?;
    self_.set("section", section.clone())?;
    Ok(self_)
}

/// `withFormType()`.
fn with_form_type(this: &Value, args: &[Value]) -> Outcome {
    let form_type = &args[0];
    let self_ = php::clone(this)?;
    self_.set("formType", form_type.clone())?;
    Ok(self_)
}

/// `withName()`.
fn with_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("name", name.clone())?;
    Ok(self_)
}

/// `withPluralName()`.
fn with_plural_name(this: &Value, args: &[Value]) -> Outcome {
    let plural_name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("pluralName", plural_name.clone())?;
    Ok(self_)
}

/// `withApplicationName()`.
fn with_application_name(this: &Value, args: &[Value]) -> Outcome {
    let application_name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("applicationName", application_name.clone())?;
    Ok(self_)
}

/// `withTemplatesDir()`.
fn with_templates_dir(this: &Value, args: &[Value]) -> Outcome {
    let templates_dir = &args[0];
    let self_ = php::clone(this)?;
    self_.set("templatesDir", templates_dir.clone())?;
    Ok(self_)
}

/// `withRoutePrefix()`.
fn with_route_prefix(this: &Value, args: &[Value]) -> Outcome {
    let route_prefix = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routePrefix", route_prefix.clone())?;
    Ok(self_)
}

/// `withRouteCondition()`.
fn with_route_condition(this: &Value, args: &[Value]) -> Outcome {
    let route_condition = &args[0];
    let self_ = php::clone(this)?;
    self_.set("routeCondition", route_condition.clone())?;
    Ok(self_)
}

/// `withIdentifier()`.
fn with_identifier(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    let self_ = php::clone(this)?;
    self_.set("identifier", identifier.clone())?;
    Ok(self_)
}

/// `hasOperation()`.
fn has_operation(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(
        match match this.get("operations")? {
            Value::Null => Value::Null,
            object => object.call("has", &[name])?,
        } {
            Value::Null => Value::from(false),
            value => value,
        },
    )
}

/// `getOperation()`.
fn get_operation(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let operations = this.get("operations")?;
    if operations.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("No Operations were found on resource %s\""),
                &match this.get("alias")? {
                    Value::Null => "".into(),
                    value => value,
                },
            ])?],
        )?);
    }
    operations.call("get", &[name])
}

/// `withOperations()`.
fn with_operations(this: &Value, args: &[Value]) -> Outcome {
    let operations = &args[0];
    let self_ = php::clone(this)?;
    self_.set("operations", operations.clone())?;
    Ok(self_)
}

/// `getRouteName()`.
fn get_route_name(this: &Value, args: &[Value]) -> Outcome {
    let short_name = &args[0];
    let section = this.call("getSection", &[])?;
    let section_prefix = if section.is_truthy() {
        php::concat(&[&section, &Value::from("_")])?
    } else {
        "".into()
    };
    php::sprintf(&[
        &Value::from("%s_%s%s_%s"),
        &match this.call("getApplicationName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        &section_prefix,
        &match this.call("getName", &[])? {
            Value::Null => "".into(),
            value => value,
        },
        short_name,
    ])
}

/// `withNormalizationContext()`.
fn with_normalization_context(this: &Value, args: &[Value]) -> Outcome {
    let normalization_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("normalizationContext", normalization_context.clone())?;
    Ok(self_)
}

/// `withDenormalizationContext()`.
fn with_denormalization_context(this: &Value, args: &[Value]) -> Outcome {
    let denormalization_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("denormalizationContext", denormalization_context.clone())?;
    Ok(self_)
}

/// `withValidationContext()`.
fn with_validation_context(this: &Value, args: &[Value]) -> Outcome {
    let validation_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("validationContext", validation_context.clone())?;
    Ok(self_)
}

/// `withDriver()`.
fn with_driver(this: &Value, args: &[Value]) -> Outcome {
    let driver = &args[0];
    let self_ = php::clone(this)?;
    self_.set("driver", driver.clone())?;
    Ok(self_)
}

/// `withVars()`.
fn with_vars(this: &Value, args: &[Value]) -> Outcome {
    let vars = &args[0];
    let self_ = php::clone(this)?;
    self_.set("vars", vars.clone())?;
    Ok(self_)
}
