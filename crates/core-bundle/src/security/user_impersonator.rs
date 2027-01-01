//! `UserImpersonator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/UserImpersonator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Security\UserImpersonator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Security\UserImpersonatorInterface"])
        .import(&[
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private string $sessionTokenParameter")
        .property("private string $sessionImpersonatorParameter")
        .property("private string $firewallContextName")
        .property("private readonly RequestStack $requestStack")
        .property("private readonly EventDispatcherInterface $eventDispatcher")
        .method(
            "__construct(\
                 RequestStack $requestStack, string $firewallContextName, \
                 EventDispatcherInterface $eventDispatcher)",
            constructor,
        )
        .method("impersonate(UserInterface $user): void", impersonate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("eventDispatcher", args[2].clone())?;
    let firewall_context_name = &args[1];
    this.set(
        "sessionTokenParameter",
        php::sprintf(&[&Value::from("_security_%s"), firewall_context_name])?,
    )?;
    this.set(
        "sessionImpersonatorParameter",
        php::sprintf(&[
            &Value::from("_security_impersonate_sylius_%s"),
            firewall_context_name,
        ])?,
    )?;
    this.set("firewallContextName", firewall_context_name.clone())?;
    Ok(Value::Null)
}

/// `impersonate()`.
fn impersonate(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let token = construct(
        r"Symfony\Component\Security\Core\Authentication\Token\UsernamePasswordToken",
        &[
            user,
            &this.get("firewallContextName")?,
            &php::array_map(&[
                &php::closure(move |args| {
                    let role = &args[0];
                    Ok(role.clone())
                }),
                &user.call("getRoles", &[])?,
            ])?,
        ],
    )?;
    let session = this.get("requestStack")?.call("getSession", &[])?;
    session.call(
        "set",
        &[
            &this.get("sessionTokenParameter")?,
            &php::serialize(&[&token])?,
        ],
    )?;
    session.call(
        "set",
        &[
            &this.get("sessionImpersonatorParameter")?,
            &Value::from(true),
        ],
    )?;
    session.call("save", &[])?;
    assert::is_instance_of(&[
        user,
        &Value::from(r"Sylius\Component\User\Model\UserInterface"),
    ])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(r"Sylius\Bundle\UserBundle\Event\UserEvent", &[user])?,
            &Value::from("sylius.user.security.impersonate"),
        ],
    )?;
    Ok(Value::Null)
}
