//! `GridExtension`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Twig/GridExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Twig\GridExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[r"Sylius\Bundle\GridBundle\Templating\Helper\GridHelper"])
        .property("private GridHelper $gridHelper")
        .setter("__construct(GridHelper $gridHelper)", "gridHelper")
        .method("getFunctions(): array", get_functions)
        .register();
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_grid_render"),
                &Value::from(php_array![this.get("gridHelper")?, "renderGrid"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_grid_render_field"),
                &Value::from(php_array![this.get("gridHelper")?, "renderField"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_grid_render_action"),
                &Value::from(php_array![this.get("gridHelper")?, "renderAction"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("sylius_grid_render_filter"),
                &Value::from(php_array![this.get("gridHelper")?, "renderFilter"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?
    ]))
}
