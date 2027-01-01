//! `CompositeNotificationProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Notification/CompositeNotificationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Notification\CompositeNotificationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Notification\NotificationProviderInterface"])
        .property("private array $notificationProviders")
        .method("__construct(iterable $notificationProviders)", constructor)
        .method(
            "getNotifications(array $context = []): array",
            get_notifications,
        )
        .method("supports(array $context = []): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let notification_providers = &args[0];
    assert::all_is_instance_of(&[
        notification_providers,
        &Value::from(r"Sylius\Bundle\AdminBundle\Notification\NotificationProviderInterface"),
        &php::sprintf(&[
            &Value::from("All notification providers should implement the \"%s\" interface."),
            &Value::from(r"Sylius\Bundle\AdminBundle\Notification\NotificationProviderInterface"),
        ])?,
    ])?;
    this.set(
        "notificationProviders",
        if notification_providers.is_a("Traversable") {
            php::iterator_to_array(&[notification_providers])?
        } else {
            notification_providers.clone()
        },
    )?;
    Ok(Value::Null)
}

/// `getNotifications()`.
fn get_notifications(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let mut notifications = Value::from(PhpArray::new());
    for (_, notification_provider) in this.get("notificationProviders")?.pairs()? {
        if notification_provider
            .call("supports", &[context])?
            .is_truthy()
        {
            notifications = php::array_merge(&[
                &notifications,
                &notification_provider.call("getNotifications", &[])?,
            ])?;
        }
    }
    Ok(notifications)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    for (_, notification_provider) in this.get("notificationProviders")?.pairs()? {
        if notification_provider
            .call("supports", &[context])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
