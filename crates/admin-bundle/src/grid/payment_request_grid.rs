//! `PaymentRequestGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/PaymentRequestGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\PaymentRequestGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\PaymentRequestGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .property("private readonly string $paymentMethodClass")
        .method("__construct(string $paymentMethodClass)", constructor)
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder.call(
        "setRepositoryMethod",
        &[
            &Value::from("createQueryBuilderForPayment"),
            &Value::from(php_array!["paymentId" => "$paymentId"]),
        ],
    )?;
    grid_builder.call("setLimits", &[&Value::from(php_array![10, 25, 50])])?;
    grid_builder.call(
        "addOrderBy",
        &[&Value::from("createdAt"), &Value::from("desc")],
    )?;
    grid_builder.call("withFields", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Field\StringField", "create", &[&Value::from("hash")])?.call("setLabel", &[&Value::from("sylius.ui.hash")])?.call("setSortable", &[&Value::from(true)])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("method"), &Value::from("@SyliusAdmin/payment_request/grid/field/method.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.payment_method")])?.call("setPath", &[&Value::from(".")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("action"), &Value::from("@SyliusAdmin/payment_request/grid/field/action.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.action")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("state"), &Value::from("@SyliusAdmin/payment_request/grid/field/state.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.state")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("createdAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.creation_date")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Field\TwigField", "create", &[&Value::from("updatedAt"), &Value::from("@SyliusAdmin/shared/grid/field/date.html.twig")])?.call("setLabel", &[&Value::from("sylius.ui.updating_date")])?.call("setSortable", &[&Value::from(true)])?.call("withOptions", &[&Value::from(php_array!["vars" => Value::from(php_array!["th_class" => "w-1 text-center"])])])?])?.call("withFilters", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\Filter", "create", &[&Value::from("payment_method"), &Value::from("ux_translatable_autocomplete")])?.call("setLabel", &[&Value::from("sylius.ui.payment_method")])?.call("setFormOptions", &[&Value::from(php_array!["extra_options" => Value::from(php_array!["class" => this.get("paymentMethodClass")?, "translation_fields" => Value::from(php_array!["name"]), "choice_label" => "name"])])])?.call("setOptions", &[&Value::from(php_array!["fields" => Value::from(php_array!["method.id"])])])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("action"), &Value::from(php_array!["sylius.ui.authorize" => "authorize", "sylius.ui.cancel" => "cancel", "sylius.ui.capture" => "capture", "sylius.ui.notify" => "notify", "sylius.ui.payout" => "payout", "sylius.ui.refund" => "refund", "sylius.ui.status" => "status", "sylius.ui.sync" => "sync"])])?.call("setLabel", &[&Value::from("sylius.ui.action")])?, &call_static(r"Sylius\Bundle\GridBundle\Builder\Filter\SelectFilter", "create", &[&Value::from("state"), &Value::from(php_array!["sylius.ui.cancelled" => "cancelled", "sylius.ui.completed" => "completed", "sylius.ui.failed" => "failed", "sylius.ui.new" => "new", "sylius.ui.processing" => "processing"])])?.call("setLabel", &[&Value::from("sylius.ui.state")])?])?.call("withItemActions", &[&call_static(r"Sylius\Bundle\GridBundle\Builder\Action\ShowAction", "create", &[])?.call("setOptions", &[&Value::from(php_array!["link" => Value::from(php_array!["route" => "sylius_admin_payment_request_show", "parameters" => Value::from(php_array!["hash" => "resource.hash", "paymentId" => "resource.payment.id"])])])])?])?;
    Ok(Value::Null)
}
