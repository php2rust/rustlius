//! `PaymentGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/PaymentGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\PaymentGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\PaymentGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $channelClass")
        .method("__construct(string $channelClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("channelClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call("setRepositoryMethod", &[&Value::from("createListQueryBuilder")])?.call("addOrderBy", &[&Value::from("createdAt"), &Value::from("desc")])?.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("createdAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.date")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("number"), &Value::from("@SyliusAdmin/shared/grid/field/order_number.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.order")])?.call("setPath", &[&Value::from("order")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("customer"), &Value::from("@SyliusAdmin/shared/grid/field/customer.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.customer")])?.call("setPath", &[&Value::from("order.customer")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-100"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("channel"), &Value::from("@SyliusAdmin/shared/grid/field/channel.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setPath", &[&Value::from("order.channel")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("state"), &Value::from("@SyliusAdmin/shared/grid/field/payment_state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center", "td_class" => "text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("state"), &Value::from("select")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?.call("setFormOptions", &[&Value::from(php_array!["choices" => Value::from(php_array!["sylius.ui.cancelled" => "cancelled", "sylius.ui.completed" => "completed", "sylius.ui.failed" => "failed", "sylius.ui.new" => "new", "sylius.ui.processing" => "processing", "sylius.ui.refunded" => "refunded"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("channel"), &Value::from("entity")])?.call("setLabel", &[&Value::from("sylius.ui.channel")])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["order.channel"])])])?.call("setFormOptions", &[&Value::from(php_array!["class" => this.get("channelClass")?])])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("list_payment_requests"), &Value::from("show")])?.call("setIcon", &[&Value::from("tabler:list-letters")])?.call("setLabel", &[&Value::from("sylius.ui.list_payment_requests")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_payment_request_index", "parameters" => Value::from(php_array!["paymentId" => "resource.id"])])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Action\Action", "create", &[&Value::from("complete"), &Value::from("apply_transition")])?.call("setLabel", &[&Value::from("sylius.ui.complete")])?.call("setIcon", &[&Value::from("tabler:credit-card-pay")])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_payment_complete", "parameters" => Value::from(php_array!["id" => "resource.id"])]), "class" => "teal", "transition" => "complete", "graph" => "sylius_payment"])])?])?;
    Ok(Value::Null)
}
