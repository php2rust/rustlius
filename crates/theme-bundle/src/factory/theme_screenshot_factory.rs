//! `ThemeScreenshotFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Factory/ThemeScreenshotFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Factory\ThemeScreenshotFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Factory\ThemeScreenshotFactoryInterface"])
        .import(&[r"Sylius\Bundle\ThemeBundle\Model\ThemeScreenshot"])
        .method(
            "createFromArray(array $data): ThemeScreenshot",
            create_from_array,
        )
        .register();
}

/// `createFromArray()`.
fn create_from_array(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    if !php::array_key_exists(&[&Value::from("path"), data])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Screenshot path is required.")],
        )?);
    }
    let theme_screenshot = construct(
        r"Sylius\Bundle\ThemeBundle\Model\ThemeScreenshot",
        &[&data.item(&Value::from("path"))?],
    )?;
    theme_screenshot.call("setTitle", &[&data.item(&Value::from("title"))?])?;
    theme_screenshot.call(
        "setDescription",
        &[&data.item(&Value::from("description"))?],
    )?;
    Ok(theme_screenshot)
}
