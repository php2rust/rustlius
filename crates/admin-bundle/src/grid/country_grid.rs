//! `CountryGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/CountryGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\CountryGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\CountryGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("addOrderBy", &[&Value::from("code"), &Value::from("asc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("name"), &Value::from("@SyliusAdmin/country/grid/field/name.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.name")])?.call("setPath", &[&Value::from(".")])?.call("setSortable", &[&Value::from(true), &Value::from("code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("code"), &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("enabled"), &Value::from("@SyliusAdmin/shared/grid/field/boolean.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("code"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("enabled"), &Value::from("boolean")])?.call("setLabel", &[&Value::from("sylius.ui.enabled")])?])?.call("withMainActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction", "create", &[])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction", "create", &[])?])?;
    Ok(Value::Null)
}
