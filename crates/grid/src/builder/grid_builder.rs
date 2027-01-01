//! `GridBuilder`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Builder/GridBuilder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Builder\GridBuilder";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .import(&[
            r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroupInterface",
            r"Sylius\Component\Grid\Builder\Action\ActionInterface",
            r"Sylius\Component\Grid\Builder\Field\FieldInterface",
            r"Sylius\Component\Grid\Builder\Filter\FilterInterface",
        ])
        .property("private string $name")
        .property("private string $driver")
        .property("private array $driverConfiguration = []")
        .property("private $provider")
        .property("private array $fields = []")
        .property("private array $sorting = []")
        .property("private array $filters = []")
        .property("private array $actionGroups = []")
        .property("private array $limits = []")
        .property("private ?string $extends = null")
        .property("private array $removals = []")
        .method(
            "private __construct(string $name, ?string $resourceClass = null)",
            constructor,
        )
        .method(
            "static create(string $name, ?string $resourceClass = null): GridBuilderInterface",
            create,
        )
        .getter("getName(): string", "name")
        .method(
            "setDriver(string $driver): GridBuilderInterface",
            set_driver,
        )
        .method(
            "setDriverOption(string $option, $value): GridBuilderInterface",
            set_driver_option,
        )
        .method(
            "setRepositoryMethod($method, array $arguments = []): GridBuilderInterface",
            set_repository_method,
        )
        .getter("getProvider(): callable|string|null", "provider")
        .method(
            "setProvider(callable|string|null $provider): GridBuilderInterface",
            set_provider,
        )
        .method("addField(FieldInterface $field): self", add_field)
        .method(
            "withFields(FieldInterface ...$fields): GridBuilderInterface",
            with_fields,
        )
        .method(
            "removeField(string $name): GridBuilderInterface",
            remove_field,
        )
        .method(
            "orderBy(string $name, string $direction = 'asc'): self",
            order_by,
        )
        .method(
            "addOrderBy(string $name, string $direction = 'asc'): self",
            add_order_by,
        )
        .method("addFilter(FilterInterface $filter): self", add_filter)
        .method(
            "withFilters(FilterInterface ...$filters): GridBuilderInterface",
            with_filters,
        )
        .method(
            "removeFilter(string $name): GridBuilderInterface",
            remove_filter,
        )
        .method(
            "addActionGroup(ActionGroupInterface $actionGroup): self",
            add_action_group,
        )
        .method("removeActionGroup(string $name): self", remove_action_group)
        .method(
            "addAction(ActionInterface $action, string $group): self",
            add_action,
        )
        .method(
            "withActions(string $group, ActionInterface ...$actions): self",
            with_actions,
        )
        .method(
            "withMainActions(ActionInterface ...$actions): self",
            with_main_actions,
        )
        .method(
            "withItemActions(ActionInterface ...$actions): self",
            with_item_actions,
        )
        .method(
            "withSubItemActions(ActionInterface ...$actions): self",
            with_sub_item_actions,
        )
        .method(
            "withBulkActions(ActionInterface ...$actions): self",
            with_bulk_actions,
        )
        .method(
            "removeAction(string $name, string $group): self",
            remove_action,
        )
        .method("setLimits(array $limits): GridBuilderInterface", set_limits)
        .method("extends(string $gridName): GridBuilderInterface", extends)
        .method("toArray(): array", to_array)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let resource_class = &args[1];
    this.set("name", name.clone())?;
    this.set("driver", Value::from("doctrine/orm"))?;
    if !resource_class.is_null() {
        this.assign_item(
            "driverConfiguration",
            &[Some("class".into())],
            resource_class.clone(),
        )?;
    }
    Ok(Value::Null)
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let resource_class = &args[1];
    construct(
        r"Sylius\Component\Grid\Builder\GridBuilder",
        &[name, resource_class],
    )
}

/// `setDriver()`.
fn set_driver(this: &Value, args: &[Value]) -> Outcome {
    let driver = &args[0];
    this.set("driver", driver.clone())?;
    Ok(this.clone())
}

/// `setDriverOption()`.
fn set_driver_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    let value = &args[1];
    this.assign_item(
        "driverConfiguration",
        &[Some(option.clone())],
        value.clone(),
    )?;
    Ok(this.clone())
}

/// `setRepositoryMethod()`.
fn set_repository_method(this: &Value, args: &[Value]) -> Outcome {
    let method = &args[0];
    let arguments = &args[1];
    this.call(
        "setDriverOption",
        &[
            &Value::from("repository"),
            &Value::from(php_array!["method" => method.clone(), "arguments" => arguments.clone()]),
        ],
    )
}

/// `setProvider()`.
fn set_provider(this: &Value, args: &[Value]) -> Outcome {
    let provider = &args[0];
    this.set("provider", provider.clone())?;
    Ok(this.clone())
}

/// `addField()`.
fn add_field(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    this.assign_item(
        "fields",
        &[Some(field.call("getName", &[])?)],
        field.clone(),
    )?;
    Ok(this.clone())
}

/// `withFields()`.
fn with_fields(this: &Value, args: &[Value]) -> Outcome {
    let fields = php::rest(args, 0);
    for (_, field) in fields.pairs()? {
        this.call("addField", &[&field])?;
    }
    Ok(this.clone())
}

/// `removeField()`.
fn remove_field(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("fields", name)?;
    this.assign_item("removals", &[Some("fields".into()), None], name.clone())?;
    Ok(this.clone())
}

/// `orderBy()`.
fn order_by(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let direction = &args[1];
    this.set(
        "sorting",
        Value::from(php_array![php::key(name)? => direction.clone()]),
    )?;
    Ok(this.clone())
}

/// `addOrderBy()`.
fn add_order_by(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let direction = &args[1];
    this.assign_item("sorting", &[Some(name.clone())], direction.clone())?;
    Ok(this.clone())
}

/// `addFilter()`.
fn add_filter(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    this.assign_item(
        "filters",
        &[Some(filter.call("getName", &[])?)],
        filter.clone(),
    )?;
    Ok(this.clone())
}

/// `withFilters()`.
fn with_filters(this: &Value, args: &[Value]) -> Outcome {
    let filters = php::rest(args, 0);
    for (_, filter) in filters.pairs()? {
        this.call("addFilter", &[&filter])?;
    }
    Ok(this.clone())
}

/// `removeFilter()`.
fn remove_filter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("filters", name)?;
    this.assign_item("removals", &[Some("filters".into()), None], name.clone())?;
    Ok(this.clone())
}

/// `addActionGroup()`.
fn add_action_group(this: &Value, args: &[Value]) -> Outcome {
    let action_group = &args[0];
    let name = action_group.call("getName", &[])?;
    if !this.get("actionGroups")?.has_item(&name)? {
        this.assign_item("actionGroups", &[Some(name.clone())], action_group.clone())?;
    }
    Ok(this.clone())
}

/// `removeActionGroup()`.
fn remove_action_group(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("actionGroups", name)?;
    this.assign_item("removals", &[Some("actions".into()), None], name.clone())?;
    Ok(this.clone())
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let group = &args[1];
    this.call(
        "addActionGroup",
        &[&call_static(
            r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroup",
            "create",
            &[group],
        )?],
    )?;
    this.get("actionGroups")?
        .item(group)?
        .call("addAction", &[action])?;
    Ok(this.clone())
}

/// `withActions()`.
fn with_actions(this: &Value, args: &[Value]) -> Outcome {
    let group = &args[0];
    let actions = php::rest(args, 1);
    for (_, action) in actions.pairs()? {
        this.call("addAction", &[&action, group])?;
    }
    Ok(this.clone())
}

/// `withMainActions()`.
fn with_main_actions(this: &Value, args: &[Value]) -> Outcome {
    let actions = php::rest(args, 0);
    this.call(
        "withActions",
        &php::values(&php::array_merge(&[
            &Value::from(php_array!["main"]),
            &php::to_array(&actions)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}

/// `withItemActions()`.
fn with_item_actions(this: &Value, args: &[Value]) -> Outcome {
    let actions = php::rest(args, 0);
    this.call(
        "withActions",
        &php::values(&php::array_merge(&[
            &Value::from(php_array!["item"]),
            &php::to_array(&actions)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}

/// `withSubItemActions()`.
fn with_sub_item_actions(this: &Value, args: &[Value]) -> Outcome {
    let actions = php::rest(args, 0);
    this.call(
        "withActions",
        &php::values(&php::array_merge(&[
            &Value::from(php_array!["subitem"]),
            &php::to_array(&actions)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}

/// `withBulkActions()`.
fn with_bulk_actions(this: &Value, args: &[Value]) -> Outcome {
    let actions = php::rest(args, 0);
    this.call(
        "withActions",
        &php::values(&php::array_merge(&[
            &Value::from(php_array!["bulk"]),
            &php::to_array(&actions)?,
        ])?)?
        .iter()
        .collect::<Vec<_>>(),
    )
}

/// `removeAction()`.
fn remove_action(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let group = &args[1];
    let action_group = this.get("actionGroups")?.item(group)?;
    if !action_group.is_null() {
        action_group.call("removeAction", &[name])?;
    }
    if !this.get("removals")?.has_item(&Value::from("actions"))? {
        this.assign_item(
            "removals",
            &[Some("actions".into())],
            Value::from(PhpArray::new()),
        )?;
    }
    if !php::is_array(&[&this.get("removals")?.item(&Value::from("actions"))?])?.is_truthy() {
        this.assign_item(
            "removals",
            &[Some("actions".into())],
            Value::from(PhpArray::new()),
        )?;
    }
    if !this
        .get("removals")?
        .item(&Value::from("actions"))?
        .has_item(group)?
    {
        this.assign_item(
            "removals",
            &[Some("actions".into()), Some(group.clone())],
            Value::from(PhpArray::new()),
        )?;
    }
    this.assign_item(
        "removals",
        &[Some("actions".into()), Some(group.clone()), None],
        name.clone(),
    )?;
    Ok(this.clone())
}

/// `setLimits()`.
fn set_limits(this: &Value, args: &[Value]) -> Outcome {
    let limits = &args[0];
    this.set("limits", limits.clone())?;
    Ok(this.clone())
}

/// `extends()`.
fn extends(this: &Value, args: &[Value]) -> Outcome {
    let grid_name = &args[0];
    this.set("extends", grid_name.clone())?;
    Ok(this.clone())
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    let mut output = Value::from(
        php_array!["driver" => Value::from(php_array!["name" => this.get("driver")?]), "removals" => this.get("removals")?],
    );
    if !this.get("provider")?.is_null() {
        php::assign(
            &mut output,
            &[Some("provider".into())],
            this.get("provider")?,
        )?;
    }
    if ops::less(
        &Value::from(0),
        &php::count(&[&this.get("driverConfiguration")?])?,
    ) {
        php::assign(
            &mut output,
            &[Some("driver".into()), Some("options".into())],
            this.get("driverConfiguration")?,
        )?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("fields")?])?) {
        php::assign(
            &mut output,
            &[Some("fields".into())],
            php::array_map(&[
                &php::closure(move |args| {
                    let field = &args[0];
                    field.call("toArray", &[])
                }),
                &this.get("fields")?,
            ])?,
        )?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("sorting")?])?) {
        php::assign(&mut output, &[Some("sorting".into())], this.get("sorting")?)?;
    }
    for (name, filter) in this.get("filters")?.pairs()? {
        php::assign(
            &mut output,
            &[Some("filters".into()), Some(name.clone())],
            filter.call("toArray", &[])?,
        )?;
    }
    for (name, action_group) in this.get("actionGroups")?.pairs()? {
        php::assign(
            &mut output,
            &[Some("actions".into()), Some(name.clone())],
            action_group.call("toArray", &[])?,
        )?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("limits")?])?) {
        php::assign(&mut output, &[Some("limits".into())], this.get("limits")?)?;
    }
    if !this.get("extends")?.is_null() {
        php::assign(&mut output, &[Some("extends".into())], this.get("extends")?)?;
    }
    Ok(output)
}
