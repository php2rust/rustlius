//! `PaymentMethodType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type/PaymentMethodType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Form\Type\PaymentMethodType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
.import(&[r"Sylius\Bundle\PaymentBundle\Generator\GatewayNameGeneratorInterface", r"Sylius\Bundle\PaymentBundle\Validator\GroupsGenerator\PaymentMethodGroupsGeneratorInterface", r"Symfony\Component\Form\FormBuilderInterface", r"Symfony\Component\OptionsResolver\OptionsResolver"])
.property("private readonly PaymentMethodGroupsGeneratorInterface $paymentMethodGroupsGenerator")
.property("private readonly GatewayNameGeneratorInterface $gatewayNameGenerator")
.method("__construct(\
                 string $dataClass, array $validationGroups, \
                 PaymentMethodGroupsGeneratorInterface $paymentMethodGroupsGenerator, \
                 GatewayNameGeneratorInterface $gatewayNameGenerator)", constructor)
.method("buildForm(FormBuilderInterface $builder, array $options): void", build_form)
.method("configureOptions(OptionsResolver $resolver): void", configure_options)
.method("getBlockPrefix(): string", get_block_prefix)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("paymentMethodGroupsGenerator", args[2].clone())?;
    this.set("gatewayNameGenerator", args[3].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    let gateway_factory = options
        .item(&Value::from("data"))?
        .call("getGatewayConfig", &[])?;
    builder.call("add", &[&Value::from("translations"), &Value::from(r"Sylius\Bundle\ResourceBundle\Form\Type\ResourceTranslationsType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\PaymentBundle\Form\Type\PaymentMethodTranslationType", "label" => "sylius.form.payment_method.name"])])?.call("add", &[&Value::from("position"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.shipping_method.position"])])?.call("add", &[&Value::from("enabled"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.payment_method.enabled"])])?.call("add", &[&Value::from("gatewayConfig"), &Value::from(r"Sylius\Bundle\PaymentBundle\Form\Type\GatewayConfigType"), &Value::from(php_array!["label" => false, "data" => gateway_factory.clone()])])?.call("addEventSubscriber", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber", &[])?])?.call("addEventListener", &[&Value::from("form.submit"), &{ let this = this.clone(); php::closure(move |args| { let this = &this; let event = &args[0];
let payment_method = event.call("getData", &[])?;
if !payment_method.is_a(r"Sylius\Component\Payment\Model\PaymentMethodInterface") {
return Ok(Value::Null);
}
let gateway_config = payment_method.call("getGatewayConfig", &[])?;
let gateway_name = gateway_config.call("getGatewayName", &[])?;
if gateway_name.is_null() && !payment_method.call("getCode", &[])?.is_null() {
gateway_config.call("setGatewayName", &[&this.get("gatewayNameGenerator")?.call("generate", &[&payment_method])?])?;
}
Ok(Value::Null) }) }])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["validation_groups" => { let this = this.clone(); php::closure(move |args| { let this = &this; let form = &args[0];
this.get("paymentMethodGroupsGenerator")?.call("__invoke", &[&form.call("getData", &[])?])
 }) }])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_payment_method".into())
}
