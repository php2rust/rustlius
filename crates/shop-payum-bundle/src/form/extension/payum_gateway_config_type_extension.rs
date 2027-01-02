//! `PayumGatewayConfigTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Form/Extension/PayumGatewayConfigTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Form\Extension\PayumGatewayConfigTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\AbstractTypeExtension")
.import(&[r"Payum\Core\Payum", r"Sylius\Bundle\PaymentBundle\CommandProvider\ServiceProviderAwareCommandProviderInterface", r"Symfony\Component\Form\FormBuilderInterface"])
.property("private Payum $payum")
.property("private ServiceProviderAwareCommandProviderInterface $gatewayFactoryCommandProvider")
.method("__construct(\
                 Payum $payum, ServiceProviderAwareCommandProviderInterface \
                 $gatewayFactoryCommandProvider)", constructor)
.method("buildForm(FormBuilderInterface $builder, array $options): void", build_form)
.method("static getExtendedTypes(): iterable", get_extended_types)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("payum", args[0].clone())?;
    this.set("gatewayFactoryCommandProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let gateway_config = event.call("getData", &[])?;
if !gateway_config.is_a(r"Sylius\Bundle\PayumBundle\Model\GatewayConfigInterface") {
return Ok(Value::Null);
}
let factory_name = gateway_config.call("getFactoryName", &[])?;
assert::not_null(&[&factory_name, &Value::from("A factory name is required.")])?;
let support_payum = Value::from(this.get("payum")?.call("getGatewayFactories", &[])?.has_item(&factory_name)?);
if !support_payum.is_truthy() {
gateway_config.call("setUsePayum", &[&Value::from(false)])?;
}
let support_payment_request = Value::from(!this.get("gatewayFactoryCommandProvider")?.call("getCommandProvider", &[&factory_name])?.is_null());
event.call("getForm", &[])?.call("add", &[&Value::from("usePayum"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.gateway_config.use_payum", "disabled" => !(support_payum.is_truthy() && support_payment_request.is_truthy()) || !gateway_config.call("getId", &[])?.is_null()])])?;
event.call("setData", &[&gateway_config])?;
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\PaymentBundle\Form\Type\GatewayConfigType"
    ]))
}
