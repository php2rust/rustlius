//! `NotificationsComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/Navbar/NotificationsComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Shared\Navbar\NotificationsComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Sylius\Bundle\AdminBundle\Notification\NotificationProviderInterface"])
        .property("protected readonly NotificationProviderInterface $notificationProvider")
        .property("protected readonly bool $areNotificationsEnabled")
        .method(
            "__construct(\
                 NotificationProviderInterface $notificationProvider, bool \
                 $areNotificationsEnabled)",
            constructor,
        )
        .method("getNotifications(): array", get_notifications)
        .getter("areNotificationsEnabled(): bool", "areNotificationsEnabled")
        .attribute(
            "getNotifications",
            "ExposeInTemplate",
            &[("name", "notifications".into())],
        )
        .attribute(
            "areNotificationsEnabled",
            "ExposeInTemplate",
            &[("name", "notifications_enabled".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("notificationProvider", args[0].clone())?;
    this.set("areNotificationsEnabled", args[1].clone())?;
    Ok(Value::Null)
}

/// `getNotifications()`.
fn get_notifications(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("areNotificationsEnabled")?.is_truthy() {
        return Ok(Value::from(PhpArray::new()));
    }
    this.get("notificationProvider")?
        .call("getNotifications", &[])
}
