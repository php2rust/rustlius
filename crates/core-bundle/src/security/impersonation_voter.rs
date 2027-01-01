//! `ImpersonationVoter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/ImpersonationVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Security\ImpersonationVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Security\Core\Authorization\Voter\CacheableVoterInterface",
            r"Symfony\Component\Security\Core\Authorization\Voter\VoterInterface",
        ])
        .import(&[
            r"Symfony\Bundle\SecurityBundle\Security\FirewallMap",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
        ])
        .property("private RequestStack $requestStack")
        .property("private FirewallMap $firewallMap")
        .method(
            "__construct(RequestStack $requestStack, FirewallMap $firewallMap)",
            constructor,
        )
        .method(
            "vote(\
                 TokenInterface $token, mixed $subject, array $attributes, mixed $vote = null): \
                 int",
            vote,
        )
        .method(
            "supportsAttribute(string $attribute): bool",
            supports_attribute,
        )
        .method("supportsType(string $subjectType): bool", supports_type)
        .method(
            "private isImpersonated(string $firewall): bool",
            is_impersonated,
        )
        .method(
            "private getMainRequestFirewallName(): ?string",
            get_main_request_firewall_name,
        )
        .method(
            "private getImpersonateKeyName(string $firewall): string",
            get_impersonate_key_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("firewallMap", args[1].clone())?;
    Ok(Value::Null)
}

/// `vote()`.
fn vote(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[1];
    let attributes = &args[2];
    let result = Value::from(0);
    for (_, attribute) in attributes.pairs()? {
        if !same(&Value::from("IS_IMPERSONATOR_SYLIUS"), &attribute) {
            continue;
        }
        let firewall = match subject.clone() {
            Value::Null => this.call("getMainRequestFirewallName", &[])?,
            value => value,
        };
        if firewall.is_truthy() {
            match php::attempt(|| {
                Ok(if this.call("isImpersonated", &[&firewall])?.is_truthy() {
                    Value::from(1)
                } else {
                    Value::from(-1)
                })
            }) {
                Ok(value) => return Ok(value),
                Err(thrown)
                    if php::is_thrown(
                        &thrown,
                        &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
                    ) => {}
                Err(thrown) => return Err(thrown),
            }
        }
        break;
    }
    Ok(result)
}

/// `supportsAttribute()`.
fn supports_attribute(_: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    Ok(Value::from(same(
        &Value::from("IS_IMPERSONATOR_SYLIUS"),
        attribute,
    )))
}

/// `supportsType()`.
fn supports_type(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(true))
}

/// `isImpersonated()`.
fn is_impersonated(this: &Value, args: &[Value]) -> Outcome {
    let firewall = &args[0];
    Ok(Value::from(
        this.get("requestStack")?
            .call("getSession", &[])?
            .call(
                "get",
                &[
                    &this.call("getImpersonateKeyName", &[firewall])?,
                    &Value::from(false),
                ],
            )?
            .is_truthy(),
    ))
}

/// `getMainRequestFirewallName()`.
fn get_main_request_firewall_name(this: &Value, _: &[Value]) -> Outcome {
    let request = this.get("requestStack")?.call("getMainRequest", &[])?;
    if !request.is_truthy() {
        return Ok(Value::Null);
    }
    Ok(
        match this
            .get("firewallMap")?
            .call("getFirewallConfig", &[&request])?
        {
            Value::Null => Value::Null,
            object => object.call("getName", &[])?,
        },
    )
}

/// `getImpersonateKeyName()`.
fn get_impersonate_key_name(_: &Value, args: &[Value]) -> Outcome {
    let firewall = &args[0];
    php::sprintf(&[&Value::from("_security_impersonate_sylius_%s"), firewall])
}
