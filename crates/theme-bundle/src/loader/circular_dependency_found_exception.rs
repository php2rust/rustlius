//! `CircularDependencyFoundException`.
//!
//! Upstream: sylius/theme-bundle/src/Loader/CircularDependencyFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Loader\CircularDependencyFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("DomainException")
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            "Throwable",
        ])
        .method(
            "__construct(array $themes, ?Throwable $previous = null)",
            constructor,
        )
        .method(
            "private getCycleFromArray(array $themes): array",
            get_cycle_from_array,
        )
        .method(
            "private formatCycleToString(array $themes): string",
            format_cycle_to_string,
        )
        .method(
            "private getFirstTheme(array $themes): ThemeInterface",
            get_first_theme,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let themes = &args[0];
    let previous = &args[1];
    let cycle = this.call("getCycleFromArray", &[themes])?;
    let message = php::sprintf(&[
        &Value::from(
            "Circular dependency was found while resolving theme \"%s\", caused by cycle \
                 \"%s\".",
        ),
        &this
            .call("getFirstTheme", &[themes])?
            .call("getName", &[])?,
        &this.call("formatCycleToString", &[&cycle])?,
    ])?;
    this.call_of(
        "DomainException",
        "__construct",
        &[&message, &Value::from(0), previous],
    )?;
    Ok(Value::Null)
}

/// `getCycleFromArray()`.
fn get_cycle_from_array(_: &Value, args: &[Value]) -> Outcome {
    let mut themes = args[0].clone();
    while !same(&php::reset(&[&themes])?, &php::end(&[&themes])?)
        || same(&Value::from(1), &php::count(&[&themes])?)
    {
        php::array_shift(&mut themes, &[])?;
    }
    if same(&Value::from(0), &php::count(&[&themes])?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("There is no cycle within given themes.")],
        )?);
    }
    Ok(themes)
}

/// `formatCycleToString()`.
fn format_cycle_to_string(_: &Value, args: &[Value]) -> Outcome {
    let themes = &args[0];
    let themes_names = php::array_map(&[
        &php::closure(move |args| {
            let theme = &args[0];
            theme.call("getName", &[])
        }),
        themes,
    ])?;
    php::implode(&[&Value::from(" -> "), &themes_names])
}

/// `getFirstTheme()`.
fn get_first_theme(_: &Value, args: &[Value]) -> Outcome {
    let themes = &args[0];
    let theme = php::reset(&[themes])?;
    Ok(theme)
}
