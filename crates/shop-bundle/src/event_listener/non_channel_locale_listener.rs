//! `NonChannelLocaleListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/EventListener/NonChannelLocaleListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\EventListener\NonChannelLocaleListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Locale\Provider\LocaleProviderInterface",
            r"Symfony\Bundle\SecurityBundle\Security\FirewallConfig",
            r"Symfony\Bundle\SecurityBundle\Security\FirewallMap",
            r"Symfony\Component\HttpKernel\Event\RequestEvent",
            r"Symfony\Component\Routing\RouterInterface",
        ])
        .property("private $firewallNames")
        .property("private RouterInterface $router")
        .property("private LocaleProviderInterface $channelBasedLocaleProvider")
        .property("private FirewallMap $firewallMap")
        .method(
            "__construct(\
                 RouterInterface $router, LocaleProviderInterface $channelBasedLocaleProvider, \
                 FirewallMap $firewallMap, array $firewallNames)",
            constructor,
        )
        .method(
            "restrictRequestLocale(RequestEvent $event): void",
            restrict_request_locale,
        )
        .method(
            "private isFirewallSupported(?FirewallConfig $firewall = null): bool",
            is_firewall_supported,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("channelBasedLocaleProvider", args[1].clone())?;
    this.set("firewallMap", args[2].clone())?;
    let firewall_names = &args[3];
    assert::not_empty(&[firewall_names])?;
    assert::all_string(&[firewall_names])?;
    this.set("firewallNames", firewall_names.clone())?;
    Ok(Value::Null)
}

/// `restrictRequestLocale()`.
fn restrict_request_locale(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    if !event.call("isMainRequest", &[])?.is_truthy() {
        return Ok(Value::Null);
    }
    let request = event.call("getRequest", &[])?;
    if !request
        .get("attributes")?
        .call("has", &[&Value::from("_locale")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let current_firewall = this
        .get("firewallMap")?
        .call("getFirewallConfig", &[&request])?;
    if !this
        .call("isFirewallSupported", &[&current_firewall])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let request_locale = request.call("getLocale", &[])?;
    if !php::in_array(&[
        &request_locale,
        &this
            .get("channelBasedLocaleProvider")?
            .call("getAvailableLocalesCodes", &[])?,
        &Value::from(true),
    ])?
    .is_truthy()
    {
        event.call("setResponse", &[&construct(r"Symfony\Component\HttpFoundation\RedirectResponse", &[&this.get("router")?.call("generate", &[&Value::from("sylius_shop_homepage"), &Value::from(php_array!["_locale" => this.get("channelBasedLocaleProvider")?.call("getDefaultLocaleCode", &[])?])])?])?])?;
    }
    Ok(Value::Null)
}

/// `isFirewallSupported()`.
fn is_firewall_supported(this: &Value, args: &[Value]) -> Outcome {
    let firewall = &args[0];
    Ok(Value::from(
        !firewall.is_null()
            && php::in_array(&[&firewall.call("getName", &[])?, &this.get("firewallNames")?])?
                .is_truthy(),
    ))
}
