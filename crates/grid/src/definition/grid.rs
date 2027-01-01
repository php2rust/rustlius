//! `Grid`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Definition/Grid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Definition\Grid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $code")
        .property("private string $driver")
        .property("private $driverConfiguration")
        .property("private $provider")
        .property("private $sorting = []")
        .property("private $limits = []")
        .property("private $fields = []")
        .property("private $filters = []")
        .property("private $actionGroups = []")
        .method(
            "private __construct(string $code, string $driver, array $driverConfiguration)",
            constructor,
        )
        .method(
            "static fromCodeAndDriverConfiguration(\
                 string $code, string $driver, array $driverConfiguration): self",
            from_code_and_driver_configuration,
        )
        .getter("getCode(): string", "code")
        .getter("getDriver(): string", "driver")
        .getter("getDriverConfiguration(): array", "driverConfiguration")
        .setter(
            "setDriverConfiguration(array $driverConfiguration): void",
            "driverConfiguration",
        )
        .getter("getProvider(): string|callable|null", "provider")
        .setter(
            "setProvider(string|callable|null $provider): void",
            "provider",
        )
        .getter("getSorting(): array", "sorting")
        .setter("setSorting(array $sorting): void", "sorting")
        .getter("getLimits(): array", "limits")
        .setter("setLimits(array $limits): void", "limits")
        .getter("getFields(): array", "fields")
        .method("getEnabledFields(): array", get_enabled_fields)
        .method("addField(Field $field): void", add_field)
        .method("removeField(string $name): void", remove_field)
        .method("getField(string $name): Field", get_field)
        .method("setField(Field $field): void", set_field)
        .method("hasField(string $name): bool", has_field)
        .getter("getActionGroups(): array", "actionGroups")
        .method("getEnabledActionGroups(): array", get_enabled_action_groups)
        .method(
            "addActionGroup(ActionGroup $actionGroup): void",
            add_action_group,
        )
        .method("removeActionGroup(string $name): void", remove_action_group)
        .method(
            "getActionGroup(string $name): ActionGroup",
            get_action_group,
        )
        .method(
            "setActionGroup(ActionGroup $actionGroup): void",
            set_action_group,
        )
        .method("getActions(string $groupName): array", get_actions)
        .method("getEnabledActions($groupName): array", get_enabled_actions)
        .method("hasActionGroup(string $name): bool", has_action_group)
        .getter("getFilters(): array", "filters")
        .method("getEnabledFilters(): array", get_enabled_filters)
        .method("addFilter(Filter $filter): void", add_filter)
        .method("removeFilter(string $name): void", remove_filter)
        .method("getFilter(string $name): Filter", get_filter)
        .method("setFilter(Filter $filter): void", set_filter)
        .method("hasFilter(string $name): bool", has_filter)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let driver = &args[1];
    let driver_configuration = &args[2];
    this.set("code", code.clone())?;
    this.set("driver", driver.clone())?;
    this.set("driverConfiguration", driver_configuration.clone())?;
    Ok(Value::Null)
}

/// `fromCodeAndDriverConfiguration()`.
fn from_code_and_driver_configuration(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let driver = &args[1];
    let driver_configuration = &args[2];
    construct(
        r"Sylius\Component\Grid\Definition\Grid",
        &[code, driver, driver_configuration],
    )
}

/// `getEnabledFields()`.
fn get_enabled_fields(this: &Value, _: &[Value]) -> Outcome {
    php::array_filter(&[
        &this.call("getFields", &[])?,
        &php::closure(move |args| {
            let field = &args[0];
            field.call("isEnabled", &[])
        }),
    ])
}

/// `addField()`.
fn add_field(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let name = field.call("getName", &[])?;
    assert::is_false(&[
        &this.call("hasField", &[&name])?,
        &php::sprintf(&[&Value::from("Field \"%s\" already exists."), &name])?,
    ])?;
    this.assign_item("fields", &[Some(name.clone())], field.clone())?;
    Ok(Value::Null)
}

/// `removeField()`.
fn remove_field(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if this.call("hasField", &[name])?.is_truthy() {
        this.unset_item("fields", name)?;
    }
    Ok(Value::Null)
}

/// `getField()`.
fn get_field(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    assert::is_true(&[
        &this.call("hasField", &[name])?,
        &php::sprintf(&[&Value::from("Field \"%s\" does not exist."), name])?,
    ])?;
    this.get("fields")?.item(name)
}

/// `setField()`.
fn set_field(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[0];
    let name = field.call("getName", &[])?;
    this.assign_item("fields", &[Some(name.clone())], field.clone())?;
    Ok(Value::Null)
}

/// `hasField()`.
fn has_field(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    php::array_key_exists(&[name, &this.get("fields")?])
}

/// `getEnabledActionGroups()`.
fn get_enabled_action_groups(this: &Value, _: &[Value]) -> Outcome {
    php::array_filter(&[
        &this.call("getActionGroups", &[])?,
        &php::closure(move |_| Ok(Value::from(true))),
    ])
}

/// `addActionGroup()`.
fn add_action_group(this: &Value, args: &[Value]) -> Outcome {
    let action_group = &args[0];
    let name = action_group.call("getName", &[])?;
    assert::is_false(&[
        &this.call("hasActionGroup", &[&name])?,
        &php::sprintf(&[&Value::from("ActionGroup \"%s\" already exists."), &name])?,
    ])?;
    this.assign_item("actionGroups", &[Some(name.clone())], action_group.clone())?;
    Ok(Value::Null)
}

/// `removeActionGroup()`.
fn remove_action_group(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if this.call("hasActionGroup", &[name])?.is_truthy() {
        this.unset_item("actionGroups", name)?;
    }
    Ok(Value::Null)
}

/// `getActionGroup()`.
fn get_action_group(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    assert::is_true(&[
        &this.call("hasActionGroup", &[name])?,
        &php::sprintf(&[&Value::from("ActionGroup \"%s\" does not exist."), name])?,
    ])?;
    this.get("actionGroups")?.item(name)
}

/// `setActionGroup()`.
fn set_action_group(this: &Value, args: &[Value]) -> Outcome {
    let action_group = &args[0];
    let name = action_group.call("getName", &[])?;
    this.assign_item("actionGroups", &[Some(name.clone())], action_group.clone())?;
    Ok(Value::Null)
}

/// `getActions()`.
fn get_actions(this: &Value, args: &[Value]) -> Outcome {
    let group_name = &args[0];
    this.call("getActionGroup", &[group_name])?
        .call("getActions", &[])
}

/// `getEnabledActions()`.
fn get_enabled_actions(this: &Value, args: &[Value]) -> Outcome {
    let group_name = &args[0];
    php::array_filter(&[
        &this.call("getActions", &[group_name])?,
        &php::closure(move |args| {
            let action = &args[0];
            action.call("isEnabled", &[])
        }),
    ])
}

/// `hasActionGroup()`.
fn has_action_group(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    php::array_key_exists(&[name, &this.get("actionGroups")?])
}

/// `getEnabledFilters()`.
fn get_enabled_filters(this: &Value, _: &[Value]) -> Outcome {
    php::array_filter(&[
        &this.call("getFilters", &[])?,
        &php::closure(move |args| {
            let filter = &args[0];
            filter.call("isEnabled", &[])
        }),
    ])
}

/// `addFilter()`.
fn add_filter(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let name = filter.call("getName", &[])?;
    assert::is_false(&[
        &this.call("hasFilter", &[&name])?,
        &php::sprintf(&[&Value::from("Filter \"%s\" already exists."), &name])?,
    ])?;
    this.assign_item("filters", &[Some(name.clone())], filter.clone())?;
    Ok(Value::Null)
}

/// `removeFilter()`.
fn remove_filter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if this.call("hasFilter", &[name])?.is_truthy() {
        this.unset_item("filters", name)?;
    }
    Ok(Value::Null)
}

/// `getFilter()`.
fn get_filter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    assert::is_true(&[
        &this.call("hasFilter", &[name])?,
        &php::sprintf(&[&Value::from("Filter \"%s\" does not exist."), name])?,
    ])?;
    this.get("filters")?.item(name)
}

/// `setFilter()`.
fn set_filter(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let name = filter.call("getName", &[])?;
    this.assign_item("filters", &[Some(name.clone())], filter.clone())?;
    Ok(Value::Null)
}

/// `hasFilter()`.
fn has_filter(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    php::array_key_exists(&[name, &this.get("filters")?])
}
