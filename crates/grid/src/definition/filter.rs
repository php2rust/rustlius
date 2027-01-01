//! `Filter`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Definition/Filter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Definition\Filter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $name")
        .property("private string $type")
        .property("private $label")
        .property("private bool $enabled = true")
        .property("private ?string $template = null")
        .property("private array $options = []")
        .property("private array $formOptions = []")
        .property("private $criteria")
        .property("private int $position = 100")
        .method(
            "private __construct(string $name, string $type)",
            constructor,
        )
        .method(
            "static fromNameAndType(string $name, string $type): self",
            from_name_and_type,
        )
        .getter("getName(): string", "name")
        .getter("getType(): string", "type")
        .getter("getLabel()", "label")
        .setter("setLabel($label): void", "label")
        .getter("isEnabled(): bool", "enabled")
        .setter("setEnabled(bool $enabled): void", "enabled")
        .getter("getTemplate(): ?string", "template")
        .setter("setTemplate(string $template): void", "template")
        .getter("getOptions(): array", "options")
        .setter("setOptions(array $options): void", "options")
        .getter("getFormOptions(): array", "formOptions")
        .setter("setFormOptions(array $formOptions): void", "formOptions")
        .getter("getPosition(): int", "position")
        .setter("setPosition(int $position): void", "position")
        .getter("getCriteria()", "criteria")
        .setter("setCriteria($criteria)", "criteria")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    this.set("name", name.clone())?;
    this.set("type", type_.clone())?;
    this.set("label", name.clone())?;
    Ok(Value::Null)
}

/// `fromNameAndType()`.
fn from_name_and_type(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    construct(r"Sylius\Component\Grid\Definition\Filter", &[name, type_])
}
