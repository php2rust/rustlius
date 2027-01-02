//! `ChangePaymentMethodType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Checkout/ChangePaymentMethodType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Checkout\ChangePaymentMethodType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private readonly array $allowedPaymentStates")
        .method(
            "__construct(array $allowedPaymentStates = ['new', 'cart'])",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("allowedPaymentStates", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call(
        "addEventListener",
        &[&Value::from("form.post_set_data"), &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let event = &args[0];
                let payments = event.call("getData", &[])?;
                let form = event.call("getForm", &[])?;
                for (key, payment) in payments.pairs()? {
                    if !php::in_array(&[
                        &payment.call("getState", &[])?,
                        &this.get("allowedPaymentStates")?,
                        &Value::from(true),
                    ])?
                    .is_truthy()
                    {
                        form.call("remove", &[&php::strval(&key)?])?;
                    }
                }
                Ok(Value::Null)
            })
        }],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\CollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_change_payment_method".into())
}
