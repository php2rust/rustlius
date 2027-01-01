//! `Renderer`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Renderer/Renderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Renderer\Renderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .property("protected string $charset = 'UTF-8'")
        .method("__construct(?string $charset = null)", constructor)
        .method(
            "protected renderHtmlAttribute(string $name, $value): string",
            render_html_attribute,
        )
        .method(
            "protected renderHtmlAttributes(array $attributes): string",
            render_html_attributes,
        )
        .method(
            "private htmlAttributesCallback(string $name, $value): string",
            html_attributes_callback,
        )
        .method("protected escape(string $value): string", escape)
        .method(
            "protected fixDoubleEscape(string $escaped): string",
            fix_double_escape,
        )
        .getter("getCharset(): string", "charset")
        .setter("setCharset(string $charset): void", "charset")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let charset = &args[0];
    if !charset.is_null() {
        this.set("charset", charset.clone())?;
    }
    Ok(Value::Null)
}

/// `renderHtmlAttribute()`.
fn render_html_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    if same(&Value::from(true), value) {
        return php::sprintf(&[
            &Value::from("%s=\"%s\""),
            name,
            &this.call("escape", &[name])?,
        ]);
    }
    if same(&Value::from(false), value) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Value cannot be false.")],
        )?);
    }
    php::sprintf(&[
        &Value::from("%s=\"%s\""),
        name,
        &this.call("escape", &[value])?,
    ])
}

/// `renderHtmlAttributes()`.
fn render_html_attributes(this: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    php::implode(&[
        &Value::from(""),
        &php::array_map(&[
            &Value::from(php_array![this.clone(), "htmlAttributesCallback"]),
            &php::array_keys(&[attributes])?,
            &php::array_values(&[attributes])?,
        ])?,
    ])
}

/// `htmlAttributesCallback()`.
fn html_attributes_callback(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    if same(&Value::from(false), value) || value.is_null() {
        return Ok("".into());
    }
    php::concat(&[
        &Value::from(" "),
        &this.call("renderHtmlAttribute", &[name, value])?,
    ])
}

/// `escape()`.
fn escape(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    this.call("fixDoubleEscape", &[&php::htmlspecialchars(&[value])?])
}

/// `fixDoubleEscape()`.
fn fix_double_escape(_: &Value, args: &[Value]) -> Outcome {
    let escaped = &args[0];
    php::strval(&php::preg_replace(&[
        &Value::from(r"/&amp;([a-z]+|(#\d+)|(#x[\da-f]+));/i"),
        &Value::from("&$1;"),
        escaped,
    ])?)
}
