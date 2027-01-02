//! `BuildZoneFormSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Form/EventListener/BuildZoneFormSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AddressingBundle\Form\EventListener\BuildZoneFormSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[r"Symfony\Component\Form\FormEvent"])
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("preSubmit(FormEvent $event): void", pre_submit)
        .register();
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array!["form.pre_submit" => "preSubmit"]))
}

/// `preSubmit()`.
fn pre_submit(_: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut data = event.call("getData", &[])?;
    if !data.has_item(&Value::from("members"))? {
        return Ok(Value::Null);
    }
    let zone = event.call("getForm", &[])?.call("getData", &[])?;
    assert::is_instance_of(&[
        &zone,
        &Value::from(r"Sylius\Component\Addressing\Model\ZoneInterface"),
    ])?;
    let members_codes = zone
        .call("getMembers", &[])?
        .call(
            "map",
            &[&php::closure(move |args| {
                let member = &args[0];
                member.call("getCode", &[])
            })],
        )?
        .call("getValues", &[])?;
    let mut members = Value::from(PhpArray::new());
    let mut newly_added_members = Value::from(PhpArray::new());
    for (_, member) in data.item(&Value::from("members"))?.pairs()? {
        if !member.has_item(&Value::from("code"))? {
            continue;
        }
        let existing_member_index = php::array_search(&[
            &member.item(&Value::from("code"))?,
            &members_codes,
            &Value::from(true),
        ])?;
        if same(&Value::from(false), &existing_member_index) {
            php::assign(&mut newly_added_members, &[None], member.clone())?;
            continue;
        }
        php::assign(
            &mut members,
            &[Some(existing_member_index.clone())],
            member.clone(),
        )?;
    }
    for (_, member) in newly_added_members.pairs()? {
        php::assign(&mut members, &[None], member)?;
    }
    php::assign(&mut data, &[Some("members".into())], members.clone())?;
    event.call("setData", &[&data])?;
    Ok(Value::Null)
}
