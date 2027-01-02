//! `OrderGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/OrderGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\OrderGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\OrderGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $channelClass")
        .property("private readonly string $customerClass")
        .property("private readonly string $productClass")
        .property("private readonly string $productVariantClass")
        .property("private readonly string $shippingMethodClass")
        .method(
            "__construct(\
                 string $channelClass, string $customerClass, string $productClass, string \
                 $productVariantClass, string $shippingMethodClass)",
            constructor,
        )
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelClass", args[0].clone())?;
    this.set("customerClass", args[1].clone())?;
    this.set("productClass", args[2].clone())?;
    this.set("productVariantClass", args[3].clone())?;
    this.set("shippingMethodClass", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("setRepositoryMethod", &[&Value::from("createCriteriaAwareSearchListQueryBuilder"), &Value::from(php_array!["criteria" => "$criteria"])])?.call("addOrderBy", &[&Value::from("number"), &Value::from("desc")])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("number"), &Value::from("@SyliusAdmin/shared/grid/field/order_number.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.number")])?.call("setPath", &[&Value::from(".")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("date"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.date")])?.call("setPath", &[&Value::from("checkoutCompletedAt")])?.call("setSortable", &[&Value::from(true), &Value::from("checkoutCompletedAt")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("customer"), &Value::from("@SyliusAdmin/order/grid/field/customer.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.customer")])?.call("setSortable", &[&Value::from(true), &Value::from("customer.lastName")])?.call("setPath", &[&Value::from(".")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-100"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("channel"), &Value::from("@SyliusAdmin/shared/grid/field/channel.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setSortable", &[&Value::from(true), &Value::from("channel.code")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("state"), &Value::from("@SyliusAdmin/order/grid/field/order_state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("paymentState"), &Value::from("@SyliusAdmin/order/grid/field/payment_state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.payment_state")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("shippingState"), &Value::from("@SyliusAdmin/order/grid/field/shipping_state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.shipping_state")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("total"), &Value::from("@SyliusAdmin/order/grid/field/order_total.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.total")])?.call("setPath", &[&Value::from(".")])?.call("setSortable", &[&Value::from(true), &Value::from("total")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-end", "td_class" => "text-end"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("currencyCode")])?.call("setLabel", &[&Value::from("sylius.ui.currency")])?.call("setSortable", &[&Value::from(true)])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("state"), &Value::from(php_array!["sylius.ui.cancelled" => "cancelled", "sylius.ui.new" => "new", "sylius.ui.fulfilled" => "fulfilled"])])?.call("setLabel", &[&Value::from("sylius.ui.state")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("product"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.product")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => true, "extra_options" => Value::from(php_array!["class" => this.get("productClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("variant"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.variant")])?.call("setFormOptions", &[&Value::from(php_array!["multiple" => true, "extra_options" => Value::from(php_array!["class" => this.get("productVariantClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "descriptor"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("number"), &Value::from("string")])?.call("setLabel", &[&Value::from("sylius.ui.number")])?.call("setFormOptions", &[&Value::from(php_array!["type" => "contains"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("customer"), &Value::from("ux_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.customer")])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("customerClass")?, "choice_label" => "nameOrEmail"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("date"), &Value::from("date")])?.call("setLabel", &[&Value::from("sylius.ui.date")])?.call("setOptions", &[&Value::from(php_array!["field" => "checkoutCompletedAt", "inclusive_to" => true])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("channel"), &Value::from("ux_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("channelClass")?, "choice_label" => "name"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("total"), &Value::from("money")])?.call("setLabel", &[&Value::from("sylius.ui.total")])?.call("setOptions", &[&Value::from(php_array!["currency_field" => "currencyCode"])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("shipping_method"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.shipping_method")])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["shipments.method.id"])])])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("shippingMethodClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\ShowAction", "create", &[])?])?;
    Ok(Value::Null)
}
