//! `ServiceGridProvider`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Provider/ServiceGridProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Provider\ServiceGridProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Provider\GridProviderInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Grid\GridInterface",
            r"Sylius\Bundle\GridBundle\Registry\GridRegistryInterface",
            r"Sylius\Component\Grid\Configuration\GridConfigurationExtenderInterface",
            r"Sylius\Component\Grid\Configuration\GridConfigurationRemovalsHandlerInterface",
            r"Sylius\Component\Grid\Configuration\GridConfigurationSortingHandlerInterface",
            r"Sylius\Component\Grid\Definition\ArrayToDefinitionConverterInterface",
            r"Sylius\Component\Grid\Definition\Grid",
            r"Sylius\Component\Grid\Mutator\GridMutatorCollectionInterface",
        ])
        .property("private ArrayToDefinitionConverterInterface $converter")
        .property("private GridRegistryInterface $gridRegistry")
        .property("private GridConfigurationExtenderInterface $gridConfigurationExtender")
        .property(
            "private GridConfigurationRemovalsHandlerInterface $gridConfigurationRemovalsHandler",
        )
        .property(
            "private GridConfigurationSortingHandlerInterface $gridConfigurationSortingHandler",
        )
        .property("private GridMutatorCollectionInterface $gridMutatorCollection")
        .method(
            "__construct(\
                 ArrayToDefinitionConverterInterface $converter, GridRegistryInterface \
                 $gridRegistry, GridConfigurationExtenderInterface $gridConfigurationExtender, \
                 ?GridConfigurationRemovalsHandlerInterface $gridConfigurationRemovalsHandler = \
                 null, ?GridConfigurationSortingHandlerInterface \
                 $gridConfigurationSortingHandler = null, ?GridMutatorCollectionInterface \
                 $gridMutatorCollection = null)",
            constructor,
        )
        .method("get(string $code): Grid", get)
        .method(
            "private extend(array $gridConfiguration, string $parentGridCode): array",
            extend,
        )
        .method(
            "private getGridConfiguration(\
                 GridInterface|\\Sylius\\Component\\Grid\\GridInterface $grid): array",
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
    let grid_registry = &args[1];
    let grid_configuration_extender = &args[2];
    let grid_configuration_removals_handler = &args[3];
    let grid_configuration_sorting_handler = &args[4];
    let grid_mutator_collection = &args[5];
    this.set("converter", converter.clone())?;
    this.set("gridRegistry", grid_registry.clone())?;
    this.set(
        "gridConfigurationExtender",
        grid_configuration_extender.clone(),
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
    let mut code = args[0].clone();
    if php::is_a(&[
        &code,
        &Value::from(r"Sylius\Bundle\GridBundle\Grid\GridInterface"),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        code = call_static(&code.text()?, "getName", &[])?;
    }
    let grid = this.get("gridRegistry")?.call("getGrid", &[&code])?;
    if grid.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\UndefinedGridException",
            &[&code],
        )?);
    }
    let mut grid_configuration = this.call("getGridConfiguration", &[&grid])?;
    if grid_configuration.has_item(&Value::from("extends"))? {
        let parent_grid_code = grid_configuration.item(&Value::from("extends"))?;
        grid_configuration = this.call("extend", &[&grid_configuration, &parent_grid_code])?;
    }
    grid_configuration = this
        .get("gridConfigurationRemovalsHandler")?
        .call("handle", &[&grid_configuration])?;
    grid_configuration = this
        .get("gridConfigurationSortingHandler")?
        .call("handle", &[&grid_configuration])?;
    this.get("converter")?
        .call("convert", &[&code, &grid_configuration])
}

/// `extend()`.
fn extend(this: &Value, args: &[Value]) -> Outcome {
    let grid_configuration = &args[0];
    let parent_grid_code = &args[1];
    let parent_grid = this
        .get("gridRegistry")?
        .call("getGrid", &[parent_grid_code])?;
    assert::not_null(&[
        &parent_grid,
        &php::sprintf(&[
            &Value::from("Parent grid with code \"%s\" does not exists."),
            parent_grid_code,
        ])?,
    ])?;
    let parent_grid_configuration = this.call("getGridConfiguration", &[&parent_grid])?;
    this.get("gridConfigurationExtender")?
        .call("extends", &[grid_configuration, &parent_grid_configuration])
}

/// `getGridConfiguration()`.
fn get_grid_configuration(this: &Value, args: &[Value]) -> Outcome {
    let grid = &args[0];
    let grid_builder;
    if grid.is_a(r"Sylius\Bundle\GridBundle\Grid\GridInterface") {
        let mut grid_configuration = grid.call("toArray", &[])?;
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
        grid_builder = call_static(
            r"Sylius\Component\Grid\Builder\GridBuilder",
            "create",
            &[&grid.call("getName", &[])?],
        )?;
        if !driver.is_null() {
            grid_builder.call("setDriver", &[&driver])?;
        }
        for (option, value) in driver_options.pairs()? {
            grid_builder.call("setDriverOption", &[&option, &value])?;
        }
        for (_, mutator) in this
            .get("gridMutatorCollection")?
            .call("get", &[&grid.call("getName", &[])?])?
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
        return Ok(new_grid_configuration);
    }
    if !grid.is_a(r"Sylius\Bundle\GridBundle\Grid\InvokableGrid") {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\LogicException",
            &[&php::sprintf(&[
                &Value::from("\"%s\" should be an instance of \"%s\""),
                &php::class_of(grid),
                &Value::from(r"Sylius\Bundle\GridBundle\Grid\InvokableGrid"),
            ])?],
        )?);
    }
    grid_builder = call_static(
        r"Sylius\Component\Grid\Builder\GridBuilder",
        "create",
        &[
            &grid.call("getName", &[])?,
            &grid.call("getResourceClass", &[])?,
        ],
    )?;
    if !grid.call("getProvider", &[])?.is_null() {
        grid_builder.call("setProvider", &[&grid.call("getProvider", &[])?])?;
    }
    grid.run(&[&grid_builder])?;
    for (_, mutator) in this
        .get("gridMutatorCollection")?
        .call("get", &[&grid.call("getName", &[])?])?
        .pairs()?
    {
        mutator.run(&[&grid_builder])?;
    }
    grid_builder.call("toArray", &[])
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
