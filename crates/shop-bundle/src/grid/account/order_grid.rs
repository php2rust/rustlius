//! `OrderGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Grid/Account/OrderGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Grid\Account\OrderGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\Grid\Account\OrderGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createByCustomerAndChannelIdQueryBuilder"), &Value::from(php_array!["expr:service('sylius.context.customer').getCustomer().getId()", "expr:service('sylius.context.channel').getChannel().getId()"])])?.call("orderBy", &[&Value::from("checkoutCompletedAt"), &Value::from("desc")])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("number"), &Value::from("@SyliusShop/account/order/grid/field/number.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.number")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\DateTimeField", "create", &[&Value::from("checkoutCompletedAt"), &Value::from("m/d/Y")])?.call("setLabel", &[&Value::from("sylius.ui.date")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("shippingAddress"), &Value::from("@SyliusShop/account/order/grid/field/address.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.ship_to")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("total"), &Value::from("@SyliusShop/account/order/grid/field/total.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.total")])?.call("setPath", &[&Value::from(".")])?.call("setSortable", &[&Value::from(true), &Value::from("total")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("state"), &Value::from("@SyliusUi/grid/field/label.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?.call("setSortable", &[&Value::from(true)])?.call("addOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["labels" => "@SyliusShop/account/order/label/state"])])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("show"), &Value::from("shop_show")])?.call("setLabel", &[&Value::from("sylius.ui.show")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_shop_account_order_show", "parameters" => Value::from(php_array!["number" => "resource.number"])])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("pay"), &Value::from("shop_pay")])?.call("setLabel", &[&Value::from("sylius.ui.pay")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_shop_order_show", "parameters" => Value::from(php_array!["tokenValue" => "resource.tokenValue"])])])])?])?;
    Ok(Value::Null)
}
