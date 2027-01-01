//! `ZoneSetup`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Installer/Setup/ZoneSetup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Installer\Setup\ZoneSetup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Installer\Setup\ZoneSetupInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private RepositoryInterface $zoneRepository")
        .property("private FactoryInterface $zoneFactory")
        .property("private FactoryInterface $zoneMemberFactory")
        .property("private ObjectManager $zoneManager")
        .method(
            "__construct(\
                 RepositoryInterface $zoneRepository, FactoryInterface $zoneFactory, \
                 FactoryInterface $zoneMemberFactory, ObjectManager $zoneManager)",
            constructor,
        )
        .method("setup(CountryInterface $country): ZoneInterface", setup)
        .method(
            "private zoneHasMemberWithCode(ZoneInterface $zone, string $code): bool",
            zone_has_member_with_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("zoneRepository", args[0].clone())?;
    this.set("zoneFactory", args[1].clone())?;
    this.set("zoneMemberFactory", args[2].clone())?;
    this.set("zoneManager", args[3].clone())?;
    Ok(Value::Null)
}

/// `setup()`.
fn setup(this: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    let mut zone = this
        .get("zoneRepository")?
        .call("findOneBy", &[&Value::from(PhpArray::new())])?;
    if zone.is_null() {
        zone = this.get("zoneFactory")?.call("createNew", &[])?;
        zone.call("setCode", &[&Value::from("default")])?;
        zone.call("setName", &[&Value::from("Default")])?;
        zone.call("setType", &[&Value::from("country")])?;
        this.get("zoneManager")?.call("persist", &[&zone])?;
    }
    if !this
        .call(
            "zoneHasMemberWithCode",
            &[&zone, &php::strval(&country.call("getCode", &[])?)?],
        )?
        .is_truthy()
    {
        let zone_member = this.get("zoneMemberFactory")?.call("createNew", &[])?;
        zone_member.call("setCode", &[&country.call("getCode", &[])?])?;
        zone.call("addMember", &[&zone_member])?;
    }
    this.get("zoneManager")?.call("flush", &[])?;
    Ok(zone)
}

/// `zoneHasMemberWithCode()`.
fn zone_has_member_with_code(_: &Value, args: &[Value]) -> Outcome {
    let zone = &args[0];
    let code = &args[1];
    for (_, member) in zone.call("getMembers", &[])?.pairs()? {
        if same(&member.call("getCode", &[])?, code) {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}
