//! `Action`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Action/Action.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Action\Action";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\Action\ActionInterface"])
        .property("private string $name")
        .property("private string $type")
        .property("private ?string $label = null")
        .property("private ?bool $enabled = null")
        .property("private ?string $template = null")
        .property("private ?string $icon = null")
        .property("private array $options = []")
        .property("private ?int $position = null")
        .method(
            "private __construct(string $name, string $type)",
            constructor,
        )
        .method(
            "static create(\
                 string $name, string $type): \
                 \\Sylius\\Component\\Grid\\Builder\\Action\\ActionInterface",
            create,
        )
        .getter("getName(): string", "name")
        .method(
            r"setLabel(string $label): \Sylius\Component\Grid\Builder\Action\ActionInterface",
            set_label,
        )
        .method(
            r"setEnabled(bool $enabled): \Sylius\Component\Grid\Builder\Action\ActionInterface",
            set_enabled,
        )
        .getter("getTemplate(): ?string", "template")
        .method(
            "setTemplate(\
                 string $template): \
                 \\Sylius\\Component\\Grid\\Builder\\Action\\ActionInterface",
            set_template,
        )
        .method(
            r"setIcon(string $icon): \Sylius\Component\Grid\Builder\Action\ActionInterface",
            set_icon,
        )
        .method(
            r"setOptions(array $options): \Sylius\Component\Grid\Builder\Action\ActionInterface",
            set_options,
        )
        .method(
            r"setPosition(int $position): \Sylius\Component\Grid\Builder\Action\ActionInterface",
            set_position,
        )
        .method("toArray(): array", to_array)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    this.set("name", name.clone())?;
    this.set("type", type_.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    construct(
        r"Sylius\Bundle\GridBundle\Builder\Action\Action",
        &[name, type_],
    )
}

/// `setLabel()`.
fn set_label(this: &Value, args: &[Value]) -> Outcome {
    let label = &args[0];
    this.set("label", label.clone())?;
    Ok(this.clone())
}

/// `setEnabled()`.
fn set_enabled(this: &Value, args: &[Value]) -> Outcome {
    let enabled = &args[0];
    this.set("enabled", enabled.clone())?;
    Ok(this.clone())
}

/// `setTemplate()`.
fn set_template(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    this.set("template", template.clone())?;
    Ok(this.clone())
}

/// `setIcon()`.
fn set_icon(this: &Value, args: &[Value]) -> Outcome {
    let icon = &args[0];
    this.set("icon", icon.clone())?;
    Ok(this.clone())
}

/// `setOptions()`.
fn set_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set("options", options.clone())?;
    Ok(this.clone())
}

/// `setPosition()`.
fn set_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    this.set("position", position.clone())?;
    Ok(this.clone())
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    let mut output = Value::from(php_array!["type" => this.get("type")?]);
    if !this.get("label")?.is_null() {
        php::assign(&mut output, &[Some("label".into())], this.get("label")?)?;
    }
    if !this.get("enabled")?.is_null() {
        php::assign(&mut output, &[Some("enabled".into())], this.get("enabled")?)?;
    }
    if !this.get("template")?.is_null() {
        php::assign(
            &mut output,
            &[Some("template".into())],
            this.get("template")?,
        )?;
    }
    if !this.get("icon")?.is_null() {
        php::assign(&mut output, &[Some("icon".into())], this.get("icon")?)?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("options")?])?) {
        php::assign(&mut output, &[Some("options".into())], this.get("options")?)?;
    }
    if !this.get("position")?.is_null() {
        php::assign(
            &mut output,
            &[Some("position".into())],
            this.get("position")?,
        )?;
    }
    Ok(output)
}
