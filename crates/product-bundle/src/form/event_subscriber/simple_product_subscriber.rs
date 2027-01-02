//! `SimpleProductSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/EventSubscriber/SimpleProductSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\EventSubscriber\SimpleProductSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .method("preSubmit(FormEvent $event): void", pre_submit)
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["form.pre_set_data" => "preSetData", "form.pre_submit" => "preSubmit"],
    ))
}

/// `preSetData()`.
fn pre_set_data(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product = event.call("getData", &[])?;
    assert::is_instance_of(&[
        &product,
        &Value::from(r"Sylius\Component\Product\Model\ProductInterface"),
    ])?;
    if product.call("isSimple", &[])?.is_truthy() {
        let form = event.call("getForm", &[])?;
        form.call("add", &[&Value::from("variant"), &Value::from(r"Sylius\Bundle\ProductBundle\Form\Type\ProductVariantType"), &Value::from(php_array!["property_path" => "variants[0]", "constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?;
        form.call("remove", &[&Value::from("options")])?;
    }
    Ok(Value::Null)
}

/// `preSubmit()`.
fn pre_submit(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut data = event.call("getData", &[])?;
    if data.is_truthy()
        && php::array_key_exists(&[&Value::from("variant"), &data])?.is_truthy()
        && php::array_key_exists(&[&Value::from("code"), &data])?.is_truthy()
    {
        {
            let value = data.item(&Value::from("code"))?;
            php::assign(
                &mut data,
                &[Some("variant".into()), Some("code".into())],
                value,
            )?;
        }
    }
    if data.is_truthy()
        && php::array_key_exists(&[&Value::from("variant"), &data])?.is_truthy()
        && php::array_key_exists(&[&Value::from("enabled"), &data])?.is_truthy()
    {
        {
            let value = data.item(&Value::from("enabled"))?;
            php::assign(
                &mut data,
                &[Some("variant".into()), Some("enabled".into())],
                value,
            )?;
        }
    }
    event.call("setData", &[&data])?;
    Ok(Value::Null)
}
