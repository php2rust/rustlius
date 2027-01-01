//! `Field`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Definition/Field.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Definition\Field";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private string $name")
        .property("private string $type")
        .property("private string $path")
        .property("private string $label")
        .property("private bool $enabled = true")
        .property("private ?string $sortable = null")
        .property("private $options = []")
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
        .getter("getPath(): string", "path")
        .setter("setPath(string $path): void", "path")
        .getter("getLabel(): string", "label")
        .setter("setLabel(string $label): void", "label")
        .getter("isEnabled(): bool", "enabled")
        .setter("setEnabled(bool $enabled): void", "enabled")
        .setter("setSortable(?string $sortable): void", "sortable")
        .getter("getSortable(): ?string", "sortable")
        .method("isSortable(): bool", is_sortable)
        .getter("getOptions(): array", "options")
        .setter("setOptions(array $options): void", "options")
        .getter("getPosition(): int", "position")
        .setter("setPosition(int $position): void", "position")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    this.set("name", name.clone())?;
    this.set("type", type_.clone())?;
    this.set("path", name.clone())?;
    this.set("label", name.clone())?;
    Ok(Value::Null)
}

/// `fromNameAndType()`.
fn from_name_and_type(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let type_ = &args[1];
    construct(r"Sylius\Component\Grid\Definition\Field", &[name, type_])
}

/// `isSortable()`.
fn is_sortable(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.get("sortable")?.is_null()))
}
