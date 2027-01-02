//! `ShipmentGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ShipmentGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ShipmentGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ShipmentGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $channelClass")
        .property("private readonly string $shippingMethodClass")
        .method(
            "__construct(string $channelClass, string $shippingMethodClass)",
            constructor,
        )
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelClass", args[0].clone())?;
    this.set("shippingMethodClass", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("setRepositoryMethod", &[&Value::from("createListQueryBuilder")])?.call("addOrderBy", &[&Value::from("createdAt"), &Value::from("desc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("createdAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.created_at")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("shippedAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.shipped_at")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("order"), &Value::from("@SyliusAdmin/shared/grid/field/order_number.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.order")])?.call("setPath", &[&Value::from("order")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("channel"), &Value::from("@SyliusAdmin/shared/grid/field/channel.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setPath", &[&Value::from("order.channel")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("state"), &Value::from("@SyliusAdmin/shared/grid/field/shipment_state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("state"), &Value::from(php_array!["sylius.ui.cancelled" => "cancelled", "sylius.ui.ready" => "ready", "sylius.ui.shipped" => "shipped"])])?.call("setLabel", &[&Value::from("sylius.ui.state")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("channel"), &Value::from("ux_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["order.channel.id"])])])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("channelClass")?, "choice_label" => "name"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("method"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.method")])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["method.id"])])])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("shippingMethodClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("ship"), &Value::from("ship_with_tracking_code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\ShowAction", "create", &[])?])?;
    Ok(Value::Null)
}
