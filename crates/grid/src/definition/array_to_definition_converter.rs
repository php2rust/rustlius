//! `ArrayToDefinitionConverter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Definition/ArrayToDefinitionConverter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Definition\ArrayToDefinitionConverter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Definition\ArrayToDefinitionConverterInterface"])
        .import(&[r"Symfony\Contracts\EventDispatcher\EventDispatcherInterface"])
        .property("private EventDispatcherInterface $eventDispatcher")
        .setter(
            "__construct(EventDispatcherInterface $eventDispatcher)",
            "eventDispatcher",
        )
        .method("convert(string $code, array $configuration): Grid", convert)
        .method(
            "private convertField(string $name, array $configuration): Field",
            convert_field,
        )
        .method(
            "private convertFilter(string $name, array $configuration): Filter",
            convert_filter,
        )
        .method(
            "private convertActionGroup(string $name, array $configuration): ActionGroup",
            convert_action_group,
        )
        .method(
            "private convertAction(string $name, array $configuration): Action",
            convert_action,
        )
        .method("private getEventName(string $code): string", get_event_name)
        .register();
}

/// `convert()`.
fn convert(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    let configuration = &args[1];
    let grid = call_static(
        r"Sylius\Component\Grid\Definition\Grid",
        "fromCodeAndDriverConfiguration",
        &[
            code,
            &configuration
                .item(&Value::from("driver"))?
                .item(&Value::from("name"))?,
            &match configuration
                .item(&Value::from("driver"))?
                .item(&Value::from("options"))?
            {
                Value::Null => Value::from(PhpArray::new()),
                value => value,
            },
        ],
    )?;
    grid.call(
        "setProvider",
        &[&configuration.item(&Value::from("provider"))?],
    )?;
    if php::array_key_exists(&[&Value::from("sorting"), configuration])?.is_truthy() {
        grid.call(
            "setSorting",
            &[&configuration.item(&Value::from("sorting"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("limits"), configuration])?.is_truthy() {
        grid.call("setLimits", &[&configuration.item(&Value::from("limits"))?])?;
    }
    for (name, field_configuration) in (match configuration.item(&Value::from("fields"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
    .pairs()?
    {
        grid.call(
            "addField",
            &[&this.call("convertField", &[&name, &field_configuration])?],
        )?;
    }
    for (name, filter_configuration) in (match configuration.item(&Value::from("filters"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
    .pairs()?
    {
        grid.call(
            "addFilter",
            &[&this.call("convertFilter", &[&name, &filter_configuration])?],
        )?;
    }
    for (name, action_group_configuration) in (match configuration.item(&Value::from("actions"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })
    .pairs()?
    {
        grid.call(
            "addActionGroup",
            &[&this.call("convertActionGroup", &[&name, &action_group_configuration])?],
        )?;
    }
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Sylius\Component\Grid\Event\GridDefinitionConverterEvent",
                &[&grid],
            )?,
            &this.call("getEventName", &[code])?,
        ],
    )?;
    Ok(grid)
}

/// `convertField()`.
fn convert_field(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let configuration = &args[1];
    let field = call_static(
        r"Sylius\Component\Grid\Definition\Field",
        "fromNameAndType",
        &[name, &configuration.item(&Value::from("type"))?],
    )?;
    if php::array_key_exists(&[&Value::from("path"), configuration])?.is_truthy() {
        field.call("setPath", &[&configuration.item(&Value::from("path"))?])?;
    }
    if php::array_key_exists(&[&Value::from("label"), configuration])?.is_truthy() {
        field.call("setLabel", &[&configuration.item(&Value::from("label"))?])?;
    }
    if php::array_key_exists(&[&Value::from("enabled"), configuration])?.is_truthy() {
        field.call(
            "setEnabled",
            &[&configuration.item(&Value::from("enabled"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("sortable"), configuration])?.is_truthy() {
        let mut sortable = configuration.item(&Value::from("sortable"))?;
        if same(&sortable, &Value::from(true)) || sortable.is_null() {
            sortable = name.clone();
        }
        if same(&sortable, &Value::from(false)) {
            sortable = Value::Null;
        }
        field.call("setSortable", &[&sortable])?;
    }
    if php::array_key_exists(&[&Value::from("position"), configuration])?.is_truthy() {
        field.call(
            "setPosition",
            &[&configuration.item(&Value::from("position"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("options"), configuration])?.is_truthy() {
        field.call(
            "setOptions",
            &[&configuration.item(&Value::from("options"))?],
        )?;
    }
    Ok(field)
}

/// `convertFilter()`.
fn convert_filter(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let configuration = &args[1];
    let filter = call_static(
        r"Sylius\Component\Grid\Definition\Filter",
        "fromNameAndType",
        &[name, &configuration.item(&Value::from("type"))?],
    )?;
    if php::array_key_exists(&[&Value::from("label"), configuration])?.is_truthy() {
        filter.call("setLabel", &[&configuration.item(&Value::from("label"))?])?;
    }
    if php::array_key_exists(&[&Value::from("template"), configuration])?.is_truthy() {
        filter.call(
            "setTemplate",
            &[&configuration.item(&Value::from("template"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("enabled"), configuration])?.is_truthy() {
        filter.call(
            "setEnabled",
            &[&configuration.item(&Value::from("enabled"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("position"), configuration])?.is_truthy() {
        filter.call(
            "setPosition",
            &[&configuration.item(&Value::from("position"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("options"), configuration])?.is_truthy() {
        filter.call(
            "setOptions",
            &[&configuration.item(&Value::from("options"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("form_options"), configuration])?.is_truthy() {
        filter.call(
            "setFormOptions",
            &[&configuration.item(&Value::from("form_options"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("default_value"), configuration])?.is_truthy() {
        filter.call(
            "setCriteria",
            &[&configuration.item(&Value::from("default_value"))?],
        )?;
    }
    Ok(filter)
}

/// `convertActionGroup()`.
fn convert_action_group(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let configuration = &args[1];
    let action_group = call_static(
        r"Sylius\Component\Grid\Definition\ActionGroup",
        "named",
        &[name],
    )?;
    for (action_name, action_configuration) in configuration.pairs()? {
        action_group.call(
            "addAction",
            &[&this.call("convertAction", &[&action_name, &action_configuration])?],
        )?;
    }
    Ok(action_group)
}

/// `convertAction()`.
fn convert_action(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let configuration = &args[1];
    let action = call_static(
        r"Sylius\Component\Grid\Definition\Action",
        "fromNameAndType",
        &[name, &configuration.item(&Value::from("type"))?],
    )?;
    if php::array_key_exists(&[&Value::from("label"), configuration])?.is_truthy() {
        action.call("setLabel", &[&configuration.item(&Value::from("label"))?])?;
    }
    if php::array_key_exists(&[&Value::from("template"), configuration])?.is_truthy() {
        action.call(
            "setTemplate",
            &[&configuration.item(&Value::from("template"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("icon"), configuration])?.is_truthy() {
        action.call("setIcon", &[&configuration.item(&Value::from("icon"))?])?;
    }
    if php::array_key_exists(&[&Value::from("enabled"), configuration])?.is_truthy() {
        action.call(
            "setEnabled",
            &[&configuration.item(&Value::from("enabled"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("position"), configuration])?.is_truthy() {
        action.call(
            "setPosition",
            &[&configuration.item(&Value::from("position"))?],
        )?;
    }
    if php::array_key_exists(&[&Value::from("options"), configuration])?.is_truthy() {
        action.call(
            "setOptions",
            &[&configuration.item(&Value::from("options"))?],
        )?;
    }
    Ok(action)
}

/// `getEventName()`.
fn get_event_name(_: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    php::sprintf(&[
        &Value::from("sylius.grid.%s"),
        &php::str_replace(&[&Value::from("sylius_"), &Value::from(""), code])?,
    ])
}
