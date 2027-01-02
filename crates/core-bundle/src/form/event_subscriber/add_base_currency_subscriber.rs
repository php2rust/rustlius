//! `AddBaseCurrencySubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/EventSubscriber/AddBaseCurrencySubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\EventSubscriber\AddBaseCurrencySubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .method(
            "private getDisabledOption(mixed $resource): bool",
            get_disabled_option,
        )
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_set_data" => "preSetData"]))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let resource = event.call("getData", &[])?;
    let disabled = this.call("getDisabledOption", &[&resource])?;
    let form = event.call("getForm", &[])?;
    form.call("add", &[&Value::from("baseCurrency"), &Value::from(r"Sylius\Bundle\CurrencyBundle\Form\Type\CurrencyChoiceType"), &Value::from(php_array!["label" => "sylius.form.channel.currency_base", "required" => true, "disabled" => disabled.clone()])])?;
    Ok(Value::Null)
}

/// `getDisabledOption()`.
fn get_disabled_option(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    if resource.is_a(r"Sylius\Component\Core\Model\ChannelInterface") {
        return Ok(Value::from(
            !resource.call("getId", &[])?.is_null()
                && !resource.call("getBaseCurrency", &[])?.is_null(),
        ));
    }
    if resource.is_null() {
        return Ok(Value::from(false));
    }
    Err(resource::exception::unexpected_type(&[
        resource,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?)
}
