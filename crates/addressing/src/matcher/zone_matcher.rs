//! `ZoneMatcher`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Matcher/ZoneMatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Matcher\ZoneMatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Addressing\Matcher\ZoneMatcherInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
            r"Sylius\Component\Addressing\Model\ZoneMemberInterface",
            r"Sylius\Component\Addressing\Repository\ZoneRepositoryInterface",
        ])
        .property("private ZoneRepositoryInterface $zoneRepository")
        .method(
            "__construct(ZoneRepositoryInterface $zoneRepository)",
            constructor,
        )
        .method(
            "match(AddressInterface $address, ?string $scope = null): ?ZoneInterface",
            match_,
        )
        .method(
            "matchAll(AddressInterface $address, ?string $scope = null): array",
            match_all,
        )
        .method(
            "private getZonesWithParentZones(array $zones): array",
            get_zones_with_parent_zones,
        )
        .method(
            "private addressBelongsToZone(AddressInterface $address, ZoneInterface $zone): bool",
            address_belongs_to_zone,
        )
        .method(
            "private addressBelongsToZoneMember(\
                 AddressInterface $address, ZoneMemberInterface $member): bool",
            address_belongs_to_zone_member,
        )
        .method(
            "private getZoneByCode(string $code): ?ZoneInterface",
            get_zone_by_code,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("zoneRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `match()`.
fn match_(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let scope = &args[1];
    let zone_by_province = this.get("zoneRepository")?.call(
        "findOneByAddressAndType",
        &[address, &Value::from("province"), scope],
    )?;
    if !zone_by_province.is_null() {
        return Ok(zone_by_province);
    }
    let zone_by_country = this.get("zoneRepository")?.call(
        "findOneByAddressAndType",
        &[address, &Value::from("country"), scope],
    )?;
    if !zone_by_country.is_null() {
        return Ok(zone_by_country);
    }
    let zone_by_member = this.get("zoneRepository")?.call(
        "findOneByAddressAndType",
        &[address, &Value::from("zone"), scope],
    )?;
    if !zone_by_member.is_null() {
        return Ok(zone_by_member);
    }
    Ok(Value::Null)
}

/// `matchAll()`.
fn match_all(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let scope = &args[1];
    let zones = this
        .get("zoneRepository")?
        .call("findByAddress", &[address])?;
    let zones_with_parents = this.call("getZonesWithParentZones", &[&zones])?;
    if scope.is_null() {
        return Ok(zones_with_parents);
    }
    php::array_filter(&[&zones_with_parents, &{
        let scope = scope.clone();
        php::closure(move |args| {
            let zone = &args[0];
            Ok(Value::from(
                same(&zone.call("getScope", &[])?, &scope)
                    || same(&zone.call("getScope", &[])?, &Value::from("all")),
            ))
        })
    }])
}

/// `getZonesWithParentZones()`.
fn get_zones_with_parent_zones(this: &Value, args: &[Value]) -> Outcome {
    let zones = &args[0];
    let parent_zones = this
        .get("zoneRepository")?
        .call("findByMembers", &[zones])?;
    if same(&Value::from(PhpArray::new()), &parent_zones) {
        return Ok(zones.clone());
    }
    php::array_merge(&[
        zones,
        &this.call("getZonesWithParentZones", &[&parent_zones])?,
    ])
}

/// `addressBelongsToZone()`.
fn address_belongs_to_zone(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let zone = &args[1];
    for (_, member) in zone.call("getMembers", &[])?.pairs()? {
        if this
            .call("addressBelongsToZoneMember", &[address, &member])?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `addressBelongsToZoneMember()`.
fn address_belongs_to_zone_member(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let member = &args[1];
    let type_;
    {
        let subject = {
            type_ = member.call("getBelongsTo", &[])?.call("getType", &[])?;
            type_.clone()
        };
        if loose(&subject, &Value::from("province")) {
            return Ok(Value::from(
                !address.call("getProvinceCode", &[])?.is_null()
                    && same(
                        &address.call("getProvinceCode", &[])?,
                        &member.call("getCode", &[])?,
                    ),
            ));
        } else if loose(&subject, &Value::from("country")) {
            return Ok(Value::from(
                !address.call("getCountryCode", &[])?.is_null()
                    && same(
                        &address.call("getCountryCode", &[])?,
                        &member.call("getCode", &[])?,
                    ),
            ));
        } else if loose(&subject, &Value::from("zone")) {
            let zone = this.call("getZoneByCode", &[&member.call("getCode", &[])?])?;
            return Ok(Value::from(
                !zone.is_null()
                    && this
                        .call("addressBelongsToZone", &[address, &zone])?
                        .is_truthy(),
            ));
        } else {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("Unexpected zone type \"%s\"."),
                    &type_,
                ])?],
            )?);
        }
    }
}

/// `getZoneByCode()`.
fn get_zone_by_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.get("zoneRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => code.clone()])],
    )
}
