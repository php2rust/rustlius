//! `AddUserFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/EventSubscriber/AddUserFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\EventSubscriber\AddUserFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("submit(FormEvent $event): void", submit)
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.submit" => "submit"]))
}

/// `submit()`.
fn submit(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let data = event.call("getData", &[])?;
    let form = event.call("getForm", &[])?;
    assert::is_instance_of(&[
        &data,
        &Value::from(r"Sylius\Component\User\Model\UserAwareInterface"),
    ])?;
    if data
        .call("getUser", &[])?
        .call("getPlainPassword", &[])?
        .is_null()
        && data.call("getUser", &[])?.call("getId", &[])?.is_null()
    {
        data.call("setUser", &[&Value::Null])?;
        event.call("setData", &[&data])?;
        form.call("remove", &[&Value::from("user")])?;
        form.call("add", &[&Value::from("user"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\User\ShopUserType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?;
    }
    Ok(Value::Null)
}
