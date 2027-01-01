//! `RenderAssetTagEvent`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Event/RenderAssetTagEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Event\RenderAssetTagEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private $type")
        .property("private $url")
        .property("private $attributes")
        .method(
            "__construct(string $type, string $url, array $attributes)",
            constructor,
        )
        .method("isScriptTag(): bool", is_script_tag)
        .method("isLinkTag(): bool", is_link_tag)
        .getter("getUrl(): string", "url")
        .getter("getAttributes(): array", "attributes")
        .method("setAttribute(string $name, $value): void", set_attribute)
        .method("removeAttribute(string $name): void", remove_attribute)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let url = &args[1];
    let attributes = &args[2];
    this.set("type", type_.clone())?;
    this.set("url", url.clone())?;
    this.set("attributes", attributes.clone())?;
    Ok(Value::Null)
}

/// `isScriptTag()`.
fn is_script_tag(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &Value::from("script"),
        &this.get("type")?,
    )))
}

/// `isLinkTag()`.
fn is_link_tag(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(&Value::from("link"), &this.get("type")?)))
}

/// `setAttribute()`.
fn set_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("attributes", &[Some(name.clone())], value.clone())?;
    Ok(Value::Null)
}

/// `removeAttribute()`.
fn remove_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.unset_item("attributes", name)?;
    Ok(Value::Null)
}
