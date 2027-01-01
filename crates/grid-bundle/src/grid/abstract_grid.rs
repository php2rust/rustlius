//! `AbstractGrid`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Grid/AbstractGrid.php

use php_class::attributes::attributed_classes;
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Grid\AbstractGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Sylius\Bundle\GridBundle\Grid\GridInterface"])
        .import(&[
            r"Sylius\Component\Grid\Attribute\AsGrid",
            r"Sylius\Component\Grid\Builder\GridBuilderInterface",
        ])
        .method("static getName(): string", get_name)
        .method("toArray(): array", to_array)
        .method(
            "buildGrid(GridBuilderInterface $gridBuilder): void",
            build_grid,
        )
        .method(
            "private createGridBuilder(): GridBuilderInterface",
            create_grid_builder,
        )
        .method(
            "private static getAsGridAttribute(): ?AsGrid",
            get_as_grid_attribute,
        )
        .register();
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.call("getAsGridAttribute", &[])?.get("name")? {
        Value::Null => php::class_of(this),
        value => value,
    })
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    let grid_builder = this.call("createGridBuilder", &[])?;
    let provider = match this.call("getAsGridAttribute", &[])? {
        Value::Null => Value::Null,
        object => object.get("provider")?,
    };
    if !provider.is_null() {
        grid_builder.call("setProvider", &[&provider])?;
    }
    let mut build_method = match this.call("getAsGridAttribute", &[])? {
        Value::Null => Value::Null,
        object => object.get("buildMethod")?,
    };
    if build_method.is_null() && php::method_exists(&[this, &Value::from("__invoke")])?.is_truthy()
    {
        build_method = "__invoke".into();
    }
    if build_method.is_null() {
        build_method = "buildGrid".into();
    }
    if !php::method_exists(&[this, &build_method])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("The configured build method \"%s\" does not exist."),
                &build_method,
            ])?],
        )?);
    }
    this.call(&build_method.text()?, &[&grid_builder])?;
    grid_builder.call("toArray", &[])
}

/// `buildGrid()`.
fn build_grid(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `createGridBuilder()`.
fn create_grid_builder(this: &Value, _: &[Value]) -> Outcome {
    let mut resource_class = match this.call("getAsGridAttribute", &[])? {
        Value::Null => Value::Null,
        object => object.get("resourceClass")?,
    };
    if resource_class.is_null()
        && this.is_a(r"Sylius\Bundle\GridBundle\Grid\ResourceAwareGridInterface")
    {
        resource_class = this.call("getResourceClass", &[])?;
    }
    let name = this.call("getName", &[])?;
    call_static(
        r"Sylius\Component\Grid\Builder\GridBuilder",
        "create",
        &[&name, &resource_class],
    )
}

/// `getAsGridAttribute()`.
fn get_as_grid_attribute(this: &Value, _: &[Value]) -> Outcome {
    let class = php::class_of(this).text()?;
    let classes = attributed_classes();
    let attributes = classes.iter().filter(|known| known.class == class);
    let Some(attribute) = attributes
        .flat_map(|known| &known.attributes)
        .find(|attribute| attribute.member.is_empty() && attribute.name == "AsGrid")
    else {
        return Ok(Value::Null);
    };
    let names = ["resourceClass", "name", "buildMethod", "provider"];
    let arguments = names.iter().enumerate().map(|(position, name)| {
        attribute
            .argument(name, position)
            .cloned()
            .unwrap_or_default()
    });
    let arguments: Vec<Value> = arguments.collect();
    construct(
        r"Sylius\Component\Grid\Attribute\AsGrid",
        &arguments.iter().collect::<Vec<_>>(),
    )
}
