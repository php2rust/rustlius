//! `AddCodeFormSubscriber`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Form/EventSubscriber/AddCodeFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Form\EventSubscriber\AddCodeFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .property("private string $type")
        .property("private array $options")
        .method(
            "__construct(?string $type = null, array $options = [])",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSetData(FormEvent $event): void", pre_set_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let options = &args[1];
    this.set(
        "type",
        match type_.clone() {
            Value::Null => r"Symfony\Component\Form\Extension\Core\Type\TextType".into(),
            value => value,
        },
    )?;
    this.set("options", options.clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_set_data" => "preSetData"]))
}

/// `preSetData()`.
fn pre_set_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let resource = event.call("getData", &[])?;
    let mut disabled = Value::from(false);
    if resource.is_a(r"Sylius\Resource\Model\CodeAwareInterface") {
        disabled = Value::from(!resource.call("getCode", &[])?.is_null());
    } else if !resource.is_null() {
        return Err(resource::exception::unexpected_type(&[
            &resource,
            &Value::from(r"Sylius\Resource\Model\CodeAwareInterface"),
        ])?);
    }
    let form = event.call("getForm", &[])?;
    form.call(
        "add",
        &[
            &Value::from("code"),
            &this.get("type")?,
            &php::array_merge(&[
                &Value::from(php_array!["label" => "sylius.ui.code"]),
                &this.get("options")?,
                &Value::from(php_array!["disabled" => disabled.clone()]),
            ])?,
        ],
    )?;
    Ok(Value::Null)
}
