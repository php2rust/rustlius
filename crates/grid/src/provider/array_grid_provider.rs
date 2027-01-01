//! `ArrayGridProvider`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Provider/ArrayGridProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Provider\ArrayGridProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Provider\GridProviderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Configuration\GridConfigurationExtenderInterface",
            r"Sylius\Component\Grid\Configuration\GridConfigurationRemovalsHandlerInterface",
            r"Sylius\Component\Grid\Configuration\GridConfigurationSortingHandlerInterface",
            r"Sylius\Component\Grid\Definition\ArrayToDefinitionConverterInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Mutator\GridMutatorCollectionInterface",
        ])
        .property("private ArrayToDefinitionConverterInterface $converter")
        .property("private GridConfigurationExtenderInterface $gridConfigurationExtender")
        .property(
            "private GridConfigurationRemovalsHandlerInterface $gridConfigurationRemovalsHandler",
        )
        .property(
            "private GridConfigurationSortingHandlerInterface $gridConfigurationSortingHandler",
        )
        .property("private GridMutatorCollectionInterface $gridMutatorCollection")
        .property("private array $gridConfigurations")
        .method(
            "__construct(\
                 ArrayToDefinitionConverterInterface $converter, array $gridConfigurations, \
                 ?GridConfigurationExtenderInterface $gridConfigurationExtender = null, \
                 ?GridConfigurationRemovalsHandlerInterface $gridConfigurationRemovalsHandler = \
                 null, ?GridConfigurationSortingHandlerInterface \
                 $gridConfigurationSortingHandler = null, ?GridMutatorCollectionInterface \
                 $gridMutatorCollection = null)",
            constructor,
        )
        .method("get(string $code): Grid", get)
        .method(
            "private getGridConfiguration(string $code): array",
            get_grid_configuration,
        )
        .method(
            "private mergeRemovals(array $existing, array $new): array",
            merge_removals,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let converter = &args[0];
    let grid_configurations = &args[1];
    let grid_configuration_extender = &args[2];
    let grid_configuration_removals_handler = &args[3];
    let grid_configuration_sorting_handler = &args[4];
    let grid_mutator_collection = &args[5];
    this.set("converter", converter.clone())?;
    this.set("gridConfigurations", grid_configurations.clone())?;
    this.set(
        "gridConfigurationExtender",
        match grid_configuration_extender.clone() {
            Value::Null => construct(
                r"Sylius\Component\Grid\Configuration\GridConfigurationExtender",
                &[],
            )?,
            value => value,
        },
    )?;
    this.set(
        "gridConfigurationRemovalsHandler",
        match grid_configuration_removals_handler.clone() {
            Value::Null => construct(
                r"Sylius\Component\Grid\Configuration\GridConfigurationRemovalsHandler",
                &[],
            )?,
            value => value,
        },
    )?;
    this.set(
        "gridConfigurationSortingHandler",
        match grid_configuration_sorting_handler.clone() {
            Value::Null => construct(
                r"Sylius\Component\Grid\Configuration\GridConfigurationSortingHandler",
                &[],
            )?,
            value => value,
        },
    )?;
    this.set(
        "gridMutatorCollection",
        match grid_mutator_collection.clone() {
            Value::Null => construct(r"Sylius\Component\Grid\Mutator\GridMutatorCollection", &[])?,
            value => value,
        },
    )?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    if !php::array_key_exists(&[code, &this.get("gridConfigurations")?])?.is_truthy() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\UndefinedGridException",
            &[code],
        )?);
    }
    php::trigger_deprecation(&[
        &Value::from("sylius/grid-bundle"),
        &Value::from("1.16"),
        &Value::from(
            "The \"%s\" grid uses the legacy grid config system, use the \"%s\" attribute \
                 instead.",
        ),
        code,
        &Value::from(r"Sylius\Component\Grid\Attribute\AsGrid"),
    ])?;
    let mut grid_configuration = this.call("getGridConfiguration", &[code])?;
    let parent_grid_code = grid_configuration.item(&Value::from("extends"))?;
    if !parent_grid_code.is_null() {
        let parent_grid_configuration = this.call("getGridConfiguration", &[&parent_grid_code])?;
        grid_configuration = this.get("gridConfigurationExtender")?.call(
            "extends",
            &[&grid_configuration, &parent_grid_configuration],
        )?;
    }
    grid_configuration = this
        .get("gridConfigurationRemovalsHandler")?
        .call("handle", &[&grid_configuration])?;
    grid_configuration = this
        .get("gridConfigurationSortingHandler")?
        .call("handle", &[&grid_configuration])?;
    this.get("converter")?
        .call("convert", &[code, &grid_configuration])
}

/// `getGridConfiguration()`.
fn get_grid_configuration(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let mut grid_configuration = this.get("gridConfigurations")?.item(code)?;
    assert::not_null(&[
        &grid_configuration,
        &php::sprintf(&[&Value::from("Grid with code \"%s\" does not exists."), code])?,
    ])?;
    let driver = grid_configuration
        .item(&Value::from("driver"))?
        .item(&Value::from("name"))?;
    let driver_options = match grid_configuration
        .item(&Value::from("driver"))?
        .item(&Value::from("options"))?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let grid_builder = call_static(
        r"Sylius\Component\Grid\Builder\GridBuilder",
        "create",
        &[code],
    )?;
    if !driver.is_null() {
        grid_builder.call("setDriver", &[&driver])?;
    }
    for (option, value) in driver_options.pairs()? {
        grid_builder.call("setDriverOption", &[&option, &value])?;
    }
    for (_, mutator) in this
        .get("gridMutatorCollection")?
        .call("get", &[code])?
        .pairs()?
    {
        mutator.run(&[&grid_builder])?;
    }
    let mut builder_configuration = grid_builder.call("toArray", &[])?;
    let builder_removals = match builder_configuration.item(&Value::from("removals"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if !same(&Value::from(PhpArray::new()), &builder_removals) {
        php::assign(
            &mut builder_configuration,
            &[Some("removals".into())],
            this.call(
                "mergeRemovals",
                &[
                    &match grid_configuration.item(&Value::from("removals"))? {
                        Value::Null => Value::from(PhpArray::new()),
                        value => value,
                    },
                    &builder_removals,
                ],
            )?,
        )?;
    }
    if builder_configuration.has_item(&Value::from("sorting"))? {
        php::unset(&mut grid_configuration, &Value::from("sorting"))?;
    }
    let new_grid_configuration =
        php::array_replace_recursive(&[&grid_configuration, &builder_configuration])?;
    Ok(new_grid_configuration)
}

/// `mergeRemovals()`.
fn merge_removals(this: &Value, args: &[Value]) -> Outcome {
    let mut existing = args[0].clone();
    let new = &args[1];
    for (key, value) in new.pairs()? {
        if php::is_int(&[&key])?.is_truthy() {
            if !php::in_array(&[&value, &existing, &Value::from(true)])?.is_truthy() {
                php::assign(&mut existing, &[None], value.clone())?;
            }
        } else if php::is_array(&[&value])?.is_truthy() {
            let sub_existing = match existing.item(&key)? {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            };
            let sub_value = value.clone();
            php::assign(
                &mut existing,
                &[Some(key.clone())],
                this.call("mergeRemovals", &[&sub_existing, &sub_value])?,
            )?;
        } else {
            php::assign(&mut existing, &[Some(key.clone())], value.clone())?;
        }
    }
    Ok(existing)
}
