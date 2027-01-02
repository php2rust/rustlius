//! `PaymentType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Form/Type/PaymentType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Form\Type\PaymentType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("method"), &Value::from(r"Sylius\Bundle\PaymentBundle\Form\Type\PaymentMethodChoiceType"), &Value::from(php_array!["label" => "sylius.form.payment.method"])])?.call("add", &[&Value::from("amount"), &Value::from(r"Sylius\Bundle\MoneyBundle\Form\Type\MoneyType"), &Value::from(php_array!["label" => "sylius.form.payment.amount"])])?.call("add", &[&Value::from("state"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => Value::from(php_array!["sylius.form.payment.state.processing" => "processing", "sylius.form.payment.state.failed" => "failed", "sylius.form.payment.state.completed" => "completed", "sylius.form.payment.state.new" => "new", "sylius.form.payment.state.cancelled" => "cancelled", "sylius.form.payment.state.refunded" => "refunded"]), "label" => "sylius.form.payment.state.header"])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_payment".into())
}
