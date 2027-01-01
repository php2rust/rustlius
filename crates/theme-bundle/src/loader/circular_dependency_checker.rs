//! `CircularDependencyChecker`.
//!
//! Upstream: sylius/theme-bundle/src/Loader/CircularDependencyChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Loader\CircularDependencyChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Loader\CircularDependencyCheckerInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface"])
        .method(
            "check(ThemeInterface $theme, array $previousThemes = []): void",
            check,
        )
        .register();
}

/// `check()`.
fn check(this: &Value, args: &[Value]) -> Outcome {
    let theme = &args[0];
    let mut previous_themes = args[1].clone();
    if same(
        &Value::from(0),
        &php::count(&[&theme.call("getParents", &[])?])?,
    ) {
        return Ok(Value::Null);
    }
    php::assign(&mut previous_themes, &[None], theme.clone())?;
    for (_, parent) in theme.call("getParents", &[])?.pairs()? {
        if php::in_array(&[&parent, &previous_themes, &Value::from(true)])?.is_truthy() {
            return Err(php::exception(
                r"Sylius\Bundle\ThemeBundle\Loader\CircularDependencyFoundException",
                &[&php::array_merge(&[
                    &previous_themes,
                    &Value::from(php_array![parent.clone()]),
                ])?],
            )?);
        }
        this.call("check", &[&parent, &previous_themes])?;
    }
    Ok(Value::Null)
}
