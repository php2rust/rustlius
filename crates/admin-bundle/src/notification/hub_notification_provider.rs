//! `HubNotificationProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Notification/HubNotificationProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Notification\HubNotificationProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Notification\NotificationProviderInterface"])
        .import(&[
            r"Psr\Clock\ClockInterface",
            r"Psr\Http\Client\ClientInterface",
            r"Psr\Http\Message\RequestFactoryInterface",
            r"Psr\Http\Message\StreamFactoryInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Contracts\Cache\CacheInterface",
        ])
        .property("private ClientInterface $client")
        .property("private RequestStack $requestStack")
        .property("private RequestFactoryInterface $requestFactory")
        .property("private StreamFactoryInterface $streamFactory")
        .property("private CacheInterface $cache")
        .property("private ClockInterface $clock")
        .property("private string $hubUri")
        .property("private string $environment")
        .property("private bool $areHubNotificationsEnabled")
        .property("private int $checkFrequency")
        .method(
            "__construct(\
                 ClientInterface $client, RequestStack $requestStack, RequestFactoryInterface \
                 $requestFactory, StreamFactoryInterface $streamFactory, CacheInterface $cache, \
                 ClockInterface $clock, string $hubUri, string $environment, bool \
                 $areHubNotificationsEnabled, int $checkFrequency)",
            constructor,
        )
        .method(
            "getNotifications(array $context = []): array",
            get_notifications,
        )
        .getter(
            "supports(array $context = []): bool",
            "areHubNotificationsEnabled",
        )
        .method("private getLatestVersion(): ?string", get_latest_version)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("client", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    this.set("requestFactory", args[2].clone())?;
    this.set("streamFactory", args[3].clone())?;
    this.set("cache", args[4].clone())?;
    this.set("clock", args[5].clone())?;
    this.set("hubUri", args[6].clone())?;
    this.set("environment", args[7].clone())?;
    this.set("areHubNotificationsEnabled", args[8].clone())?;
    this.set("checkFrequency", args[9].clone())?;
    Ok(Value::Null)
}

/// `getNotifications()`.
fn get_notifications(this: &Value, _: &[Value]) -> Outcome {
    let latest_version = this.get("cache")?.call(
        "get",
        &[&Value::from("latest_sylius_version"), &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let item = &args[0];
                item.call(
                    "expiresAfter",
                    &[&ops::mul(&this.get("checkFrequency")?, &Value::from(60))?],
                )?;
                this.call("getLatestVersion", &[])
            })
        }],
    )?;
    if latest_version.is_null() || same(&latest_version, &Value::from("2.3.6")) {
        return Ok(Value::from(PhpArray::new()));
    }
    Ok(Value::from(
        php_array!["latest_sylius_version" => Value::from(php_array!["message" => "sylius.ui.notifications.new_version_of_sylius_available", "latest_version" => latest_version])],
    ))
}

/// `getLatestVersion()`. The port does not ask for it: PHP sends the host name
/// of the shop, the locale and the browser to the makers of Sylius.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method of PHP")]
const fn get_latest_version(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
