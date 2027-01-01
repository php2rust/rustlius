//! `Config`.
//!
//! Upstream: league/flysystem/src/Config.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\Config";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("private array $options")
        .method("__construct(array $options = [])", constructor)
        .method("get(string $property, $default = null)", get)
        .method("extend(array $options): Config", extend)
        .method("withDefaults(array $defaults): Config", with_defaults)
        .getter("toArray(): array", "options")
        .method(
            "withSetting(string $property, mixed $setting): Config",
            with_setting,
        )
        .method(
            "withoutSettings(string ...$settings): Config",
            without_settings,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("options", args[0].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let property = &args[0];
    let default = &args[1];
    Ok(match this.get("options")?.item(property)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `extend()`.
fn extend(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    construct(
        r"League\Flysystem\Config",
        &[&php::array_merge(&[&this.get("options")?, options])?],
    )
}

/// `withDefaults()`.
fn with_defaults(this: &Value, args: &[Value]) -> Outcome {
    let defaults = &args[0];
    construct(
        r"League\Flysystem\Config",
        &[&ops::add(&this.get("options")?, defaults)?],
    )
}

/// `withSetting()`.
fn with_setting(this: &Value, args: &[Value]) -> Outcome {
    let property = &args[0];
    let setting = &args[1];
    this.call(
        "extend",
        &[&Value::from(
            php_array![php::key(property)? => setting.clone()],
        )],
    )
}

/// `withoutSettings()`.
fn without_settings(this: &Value, args: &[Value]) -> Outcome {
    let settings = php::rest(args, 0);
    construct(
        r"League\Flysystem\Config",
        &[&php::array_diff_key(&[
            &this.get("options")?,
            &php::array_flip(&[&settings])?,
        ])?],
    )
}
