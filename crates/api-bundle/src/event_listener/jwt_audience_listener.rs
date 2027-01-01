//! `JwtAudienceListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventListener/JwtAudienceListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventListener\JwtAudienceListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Lexik\Bundle\JWTAuthenticationBundle\Event\JWTCreatedEvent",
            r"Lexik\Bundle\JWTAuthenticationBundle\Event\JWTDecodedEvent",
            r"Psr\Log\LoggerInterface",
            r"Symfony\Bundle\SecurityBundle\Security\FirewallMap",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("private FirewallMap $firewallMap")
        .property("private RequestStack $requestStack")
        .property("private LoggerInterface $logger")
        .property("private array $firewallExpectations")
        .method(
            "__construct(\
                 FirewallMap $firewallMap, RequestStack $requestStack, LoggerInterface $logger, \
                 array $firewallExpectations)",
            constructor,
        )
        .method("onJwtCreated(JWTCreatedEvent $event): void", on_jwt_created)
        .method("onJwtDecoded(JWTDecodedEvent $event): void", on_jwt_decoded)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("firewallMap", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    this.set("logger", args[2].clone())?;
    this.set("firewallExpectations", args[3].clone())?;
    Ok(Value::Null)
}

/// `onJwtCreated()`.
fn on_jwt_created(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getUser", &[])?;
    for (_, expectation) in this.get("firewallExpectations")?.pairs()? {
        if !user.is_a(&expectation.item(&Value::from("principal"))?.text()?) {
            continue;
        }
        event.call(
            "setData",
            &[&php::array_merge(&[
                &php::to_array(&event.call("getData", &[])?)?,
                &Value::from(php_array!["aud" => expectation.item(&Value::from("audience"))?]),
                &Value::from(
                    php_array!["principal_type" => expectation.item(&Value::from("principal"))?],
                ),
            ])?],
        )?;
        return Ok(Value::Null);
    }
    Ok(Value::Null)
}

/// `onJwtDecoded()`.
fn on_jwt_decoded(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let request = this.get("requestStack")?.call("getCurrentRequest", &[])?;
    let firewall_name = if request.is_null() {
        Value::Null
    } else {
        match this
            .get("firewallMap")?
            .call("getFirewallConfig", &[&request])?
        {
            Value::Null => Value::Null,
            object => object.call("getName", &[])?,
        }
    };
    let expectations = match this.get("firewallExpectations")?.item(&firewall_name)? {
        Value::Null => Value::Null,
        value => value,
    };
    let payload = event.call("getPayload", &[])?;
    let audience = php::to_array(&match payload.item(&Value::from("aud"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    })?;
    if expectations.is_null()
        || !php::in_array(&[
            &expectations.item(&Value::from("audience"))?,
            &audience,
            &Value::from(true),
        ])?
        .is_truthy()
        || !same(
            &match payload.item(&Value::from("principal_type"))? {
                Value::Null => Value::Null,
                value => value,
            },
            &expectations.item(&Value::from("principal"))?,
        )
    {
        this.get("logger")?.call("warning", &[&Value::from("Rejected JWT due to audience/principal-type mismatch."), &Value::from(php_array!["firewall" => firewall_name.clone(), "aud" => match payload.item(&Value::from("aud"))? { Value::Null => Value::Null, value => value }, "principal_type" => match payload.item(&Value::from("principal_type"))? { Value::Null => Value::Null, value => value }])])?;
        event.call("markAsInvalid", &[])?;
    }
    Ok(Value::Null)
}
