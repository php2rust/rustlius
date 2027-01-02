//! `BuildProductVariantFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber/BuildProductVariantFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\BuildProductVariantFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Component\Form\FormEvent",
            r"Symfony\Component\Form\FormFactoryInterface",
        ])
        .property("private FormFactoryInterface $factory")
        .property("private bool $disabled")
        .method(
            "__construct(FormFactoryInterface $factory, bool $disabled = false)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("disabled", args[1].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_set_data" => "preSetData"]))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product_variant = event.call("getData", &[])?;
    let form = event.call("getForm", &[])?;
    if product_variant.is_null() {
        return Ok(Value::Null);
    }
    let product = product_variant.call("getProduct", &[])?;
    if !product.call("hasOptions", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    form.call("add", &[&this.get("factory")?.call("createNamed", &[&Value::from("optionValues"), &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueCollectionType"), &product_variant.call("getOptionValues", &[])?, &Value::from(php_array!["disabled" => this.get("disabled")?, "options" => product.call("getOptions", &[])?, "auto_initialize" => false])])?])?;
    Ok(Value::Null)
}
