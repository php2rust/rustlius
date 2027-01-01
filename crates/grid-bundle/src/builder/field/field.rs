//! `Field`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Field/Field.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Field\Field";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\Field\FieldInterface"])
        .property("private string $name")
        .property("private string $type")
        .property("private ?string $path = null")
        .property("private ?string $label = null")
        .property("private ?bool $enabled = null")
        .property("private $sortable")
        .property("private ?int $position = null")
        .property("private array $options = []")
        .method(
            "private __construct(string $name, string $type)",
            constructor,
        )
        .method(
            "static create(\
                 string $name, string $type): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            create,
        )
        .getter("getName(): string", "name")
        .getter("getPath(): ?string", "path")
        .method(
            r"setPath(?string $path): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            set_path,
        )
        .getter("getLabel(): ?string", "label")
        .method(
            r"setLabel(?string $label): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            set_label,
        )
        .method("isEnabled(): bool", is_enabled)
        .method(
            r"setEnabled(bool $enabled): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            set_enabled,
        )
        .method("isSortable(): bool", is_sortable)
        .method(
            "setSortable(\
                 bool $sortable, ?string $path = null): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            set_sortable,
        )
        .getter("getPosition(): ?int", "position")
        .method(
            r"setPosition(?int $position): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            set_position,
        )
        .getter("getOptions(): array", "options")
        .method(
            r"setOptions(array $options): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            set_options,
        )
        .method(
            "setOption(\
                 string $option, $value): \
                 \\Sylius\\Component\\Grid\\Builder\\Field\\FieldInterface",
            set_option,
        )
        .method(
            r"addOptions(array $options): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            add_options,
        )
        .method("withOptions(array $options): self", with_options)
        .method(
            r"removeOption(string $option): \Sylius\Component\Grid\Builder\Field\FieldInterface",
            remove_option,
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
        r"Sylius\Bundle\GridBundle\Builder\Field\Field",
        &[name, type_],
    )
}

/// `setPath()`.
fn set_path(this: &Value, args: &[Value]) -> Outcome {
    let path = &args[0];
    this.set("path", path.clone())?;
    Ok(this.clone())
}

/// `setLabel()`.
fn set_label(this: &Value, args: &[Value]) -> Outcome {
    let label = &args[0];
    this.set("label", label.clone())?;
    Ok(this.clone())
}

/// `isEnabled()`.
fn is_enabled(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("enabled")? {
        Value::Null => Value::from(true),
        value => value,
    })
}

/// `setEnabled()`.
fn set_enabled(this: &Value, args: &[Value]) -> Outcome {
    let enabled = &args[0];
    this.set("enabled", enabled.clone())?;
    Ok(this.clone())
}

/// `isSortable()`.
fn is_sortable(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("sortable")?.is_null()))
}

/// `setSortable()`.
fn set_sortable(this: &Value, args: &[Value]) -> Outcome {
    let sortable = &args[0];
    let path = &args[1];
    if sortable.is_truthy() {
        this.set(
            "sortable",
            match path.clone() {
                value if value.is_truthy() => value,
                _ => Value::from(true),
            },
        )?;
    } else {
        this.set("sortable", Value::Null)?;
    }
    Ok(this.clone())
}

/// `setPosition()`.
fn set_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    this.set("position", position.clone())?;
    Ok(this.clone())
}

/// `setOptions()`.
fn set_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set("options", options.clone())?;
    Ok(this.clone())
}

/// `setOption()`.
fn set_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    let value = &args[1];
    this.assign_item("options", &[Some(option.clone())], value.clone())?;
    Ok(this.clone())
}

/// `addOptions()`.
fn add_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set(
        "options",
        php::array_merge(&[&this.get("options")?, options])?,
    )?;
    Ok(this.clone())
}

/// `withOptions()`.
fn with_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set(
        "options",
        php::array_merge(&[
            &php::to_array(&this.get("options")?)?,
            &php::to_array(options)?,
        ])?,
    )?;
    Ok(this.clone())
}

/// `removeOption()`.
fn remove_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    this.unset_item("options", option)?;
    Ok(this.clone())
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    let mut output = Value::from(php_array!["type" => this.get("type")?]);
    if !this.get("label")?.is_null() {
        php::assign(&mut output, &[Some("label".into())], this.get("label")?)?;
    }
    if !this.get("path")?.is_null() {
        php::assign(&mut output, &[Some("path".into())], this.get("path")?)?;
    }
    if !this.get("enabled")?.is_null() {
        php::assign(&mut output, &[Some("enabled".into())], this.get("enabled")?)?;
    }
    if !this.get("sortable")?.is_null() {
        php::assign(
            &mut output,
            &[Some("sortable".into())],
            this.get("sortable")?,
        )?;
    }
    if !this.get("position")?.is_null() {
        php::assign(
            &mut output,
            &[Some("position".into())],
            this.get("position")?,
        )?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("options")?])?) {
        php::assign(&mut output, &[Some("options".into())], this.get("options")?)?;
    }
    Ok(output)
}
