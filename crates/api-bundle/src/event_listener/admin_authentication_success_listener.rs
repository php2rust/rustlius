//! `AdminAuthenticationSuccessListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/EventListener/AdminAuthenticationSuccessListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\EventListener\AdminAuthenticationSuccessListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"ApiPlatform\Metadata\IriConverterInterface",
            r"Lexik\Bundle\JWTAuthenticationBundle\Event\AuthenticationSuccessEvent",
        ])
        .property("private IriConverterInterface $iriConverter")
        .method(
            "__construct(IriConverterInterface $iriConverter)",
            constructor,
        )
        .method(
            "onAuthenticationSuccessResponse(AuthenticationSuccessEvent $event): void",
            on_authentication_success_response,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("iriConverter", args[0].clone())?;
    Ok(Value::Null)
}

/// `onAuthenticationSuccessResponse()`.
fn on_authentication_success_response(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let mut data = event.call("getData", &[])?;
    let admin_user = event.call("getUser", &[])?;
    if !admin_user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Ok(Value::Null);
    }
    php::assign(
        &mut data,
        &[Some("adminUser".into())],
        this.get("iriConverter")?
            .call("getIriFromResource", &[&admin_user])?,
    )?;
    event.call("setData", &[&data])?;
    Ok(Value::Null)
}
