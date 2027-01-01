//! `ZoneMemberIntegrityListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/EventListener/ZoneMemberIntegrityListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\EventListener\ZoneMemberIntegrityListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Addressing\Checker\CountryProvincesDeletionCheckerInterface",
            r"Sylius\Component\Addressing\Checker\ZoneDeletionCheckerInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Session\SessionInterface",
        ])
        .property("private RequestStack $requestStack")
        .property("private ZoneDeletionCheckerInterface $zoneDeletionChecker")
        .property(
            "private CountryProvincesDeletionCheckerInterface $countryProvincesDeletionChecker",
        )
        .method(
            "__construct(\
                 RequestStack $requestStack, ZoneDeletionCheckerInterface $zoneDeletionChecker, \
                 CountryProvincesDeletionCheckerInterface $countryProvincesDeletionChecker)",
            constructor,
        )
        .method(
            "protectFromRemovingZone(GenericEvent $event): void",
            protect_from_removing_zone,
        )
        .method(
            "protectFromRemovingProvinceWithinCountry(GenericEvent $event): void",
            protect_from_removing_province_within_country,
        )
        .method("private getSession(): SessionInterface", get_session)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("zoneDeletionChecker", args[1].clone())?;
    this.set("countryProvincesDeletionChecker", args[2].clone())?;
    Ok(Value::Null)
}

/// `protectFromRemovingZone()`.
fn protect_from_removing_zone(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let zone = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &zone,
        &Value::from(r"Sylius\Component\Addressing\Model\ZoneInterface"),
    ])?;
    if !this
        .get("zoneDeletionChecker")?
        .call("isDeletable", &[&zone])?
        .is_truthy()
    {
        let flashes = this
            .call("getSession", &[])?
            .call("getBag", &[&Value::from("flashes")])?;
        flashes.call("add", &[&Value::from("error"), &Value::from(php_array!["message" => "sylius.resource.delete_error", "parameters" => Value::from(php_array!["%resource%" => "Zone"])])])?;
        event.call("stopPropagation", &[])?;
    }
    Ok(Value::Null)
}

/// `protectFromRemovingProvinceWithinCountry()`.
fn protect_from_removing_province_within_country(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let country = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &country,
        &Value::from(r"Sylius\Component\Addressing\Model\CountryInterface"),
    ])?;
    if !this
        .get("countryProvincesDeletionChecker")?
        .call("isDeletable", &[&country])?
        .is_truthy()
    {
        let flashes = this
            .call("getSession", &[])?
            .call("getBag", &[&Value::from("flashes")])?;
        flashes.call("add", &[&Value::from("error"), &Value::from(php_array!["message" => "sylius.resource.delete_error", "parameters" => Value::from(php_array!["%resource%" => "Province"])])])?;
        event.call("stopPropagation", &[])?;
    }
    Ok(Value::Null)
}

/// `getSession()`.
fn get_session(this: &Value, _: &[Value]) -> Outcome {
    this.get("requestStack")?.call("getSession", &[])
}
