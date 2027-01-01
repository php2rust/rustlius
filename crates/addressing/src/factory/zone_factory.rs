//! `ZoneFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Factory/ZoneFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Factory\ZoneFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Factory\ZoneFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .property("private FactoryInterface $zoneMemberFactory")
        .method(
            "__construct(FactoryInterface $factory, FactoryInterface $zoneMemberFactory)",
            constructor,
        )
        .method("createNew(): ZoneInterface", create_new)
        .method("createTyped(string $type): ZoneInterface", create_typed)
        .method(
            "createWithMembers(array $membersCodes): ZoneInterface",
            create_with_members,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    this.set("zoneMemberFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createTyped()`.
fn create_typed(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let zone = this.call("createNew", &[])?;
    zone.call("setType", &[type_])?;
    Ok(zone)
}

/// `createWithMembers()`.
fn create_with_members(this: &Value, args: &[Value]) -> Outcome {
    let members_codes = &args[0];
    let zone = this.call("createNew", &[])?;
    for (_, member_code) in members_codes.pairs()? {
        let zone_member = this.get("zoneMemberFactory")?.call("createNew", &[])?;
        zone_member.call("setCode", &[&member_code])?;
        zone.call("addMember", &[&zone_member])?;
    }
    Ok(zone)
}
