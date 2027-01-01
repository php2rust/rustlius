//! `ZoneDeletionChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Checker/ZoneDeletionChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Checker\ZoneDeletionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Addressing\Checker\ZoneDeletionCheckerInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $zoneMemberRepository")
        .method(
            "__construct(RepositoryInterface $zoneMemberRepository)",
            constructor,
        )
        .method("isDeletable(ZoneInterface $zone): bool", is_deletable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("zoneMemberRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `isDeletable()`.
fn is_deletable(this: &Value, args: &[Value]) -> Outcome {
    let zone = &args[0];
    let zone_member = this.get("zoneMemberRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => zone.call("getCode", &[])?],
        )],
    )?;
    Ok(Value::from(zone_member.is_null()))
}
