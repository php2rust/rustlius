//! `Filter`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Builder/Filter/Filter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Builder\Filter\Filter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Builder\Filter\FilterInterface"])
        .property("private string $name")
        .property("private string $type")
        .property("private string|bool|null $label = null")
        .property("private ?bool $enabled = null")
        .property("private ?string $template = null")
        .property("private array $options = []")
        .property("private array $formOptions = []")
        .property("private array $criteria = []")
        .property("private mixed $defaultValue = null")
        .method(
            "private __construct(string $name, string $type)",
            constructor,
        )
        .method(
            "static create(\
                 string $name, string $type): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            create,
        )
        .getter("getName(): string", "name")
        .getter("getLabel(): string|bool|null", "label")
        .method(
            "setLabel(\
                 string|bool|null $label): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            set_label,
        )
        .method(
            r"setEnabled(bool $enabled): \Sylius\Component\Grid\Builder\Filter\FilterInterface",
            set_enabled,
        )
        .method("isEnabled(): bool", is_enabled)
        .getter("getTemplate(): ?string", "template")
        .method(
            "setTemplate(\
                 ?string $template): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            set_template,
        )
        .getter("getOptions(): array", "options")
        .method(
            r"setOptions(array $options): \Sylius\Component\Grid\Builder\Filter\FilterInterface",
            set_options,
        )
        .method(
            "addOption(\
                 string $option, $value): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            add_option,
        )
        .method(
            r"removeOption(string $option): \Sylius\Component\Grid\Builder\Filter\FilterInterface",
            remove_option,
        )
        .getter("getFormOptions(): array", "formOptions")
        .method(
            "setFormOptions(\
                 array $formOptions): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            set_form_options,
        )
        .method(
            "addFormOption(\
                 string $option, $value): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            add_form_option,
        )
        .method(
            "removeFormOption(\
                 string $option): \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            remove_form_option,
        )
        .getter("getCriteria(): array", "criteria")
        .method(
            r"setCriteria(array $criteria): \Sylius\Component\Grid\Builder\Filter\FilterInterface",
            set_criteria,
        )
        .getter("getDefaultValue(): mixed", "defaultValue")
        .method(
            "setDefaultValue(\
                 mixed $defaultValue): \
                 \\Sylius\\Component\\Grid\\Builder\\Filter\\FilterInterface",
            set_default_value,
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
        r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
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

/// `isEnabled()`.
fn is_enabled(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("enabled")? {
        Value::Null => Value::from(true),
        value => value,
    })
}

/// `setTemplate()`.
fn set_template(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    this.set("template", template.clone())?;
    Ok(this.clone())
}

/// `setOptions()`.
fn set_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set("options", options.clone())?;
    Ok(this.clone())
}

/// `addOption()`.
fn add_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    let value = &args[1];
    this.assign_item("options", &[Some(option.clone())], value.clone())?;
    Ok(this.clone())
}

/// `removeOption()`.
fn remove_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    this.unset_item("options", option)?;
    Ok(this.clone())
}

/// `setFormOptions()`.
fn set_form_options(this: &Value, args: &[Value]) -> Outcome {
    let form_options = &args[0];
    this.set("formOptions", form_options.clone())?;
    Ok(this.clone())
}

/// `addFormOption()`.
fn add_form_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    let value = &args[1];
    this.assign_item("formOptions", &[Some(option.clone())], value.clone())?;
    Ok(this.clone())
}

/// `removeFormOption()`.
fn remove_form_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    this.unset_item("formOptions", option)?;
    Ok(this.clone())
}

/// `setCriteria()`.
fn set_criteria(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    this.set("criteria", criteria.clone())?;
    Ok(this.clone())
}

/// `setDefaultValue()`.
fn set_default_value(this: &Value, args: &[Value]) -> Outcome {
    let default_value = &args[0];
    this.set("defaultValue", default_value.clone())?;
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
    if ops::less(&Value::from(0), &php::count(&[&this.get("options")?])?) {
        php::assign(&mut output, &[Some("options".into())], this.get("options")?)?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("formOptions")?])?) {
        php::assign(
            &mut output,
            &[Some("form_options".into())],
            this.get("formOptions")?,
        )?;
    }
    if ops::less(&Value::from(0), &php::count(&[&this.get("criteria")?])?) {
        php::assign(
            &mut output,
            &[Some("criteria".into())],
            this.get("criteria")?,
        )?;
    }
    if !this.get("defaultValue")?.is_null() {
        php::assign(
            &mut output,
            &[Some("default_value".into())],
            this.get("defaultValue")?,
        )?;
    }
    Ok(output)
}
