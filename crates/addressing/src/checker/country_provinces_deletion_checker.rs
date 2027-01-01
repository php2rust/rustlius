//! `CountryProvincesDeletionChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Checker/CountryProvincesDeletionChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Checker\CountryProvincesDeletionChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Checker\CountryProvincesDeletionCheckerInterface",
        ])
        .import(&[
            r"Sylius\Component\Addressing\Model\CountryInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $zoneMemberRepository")
        .property("private RepositoryInterface $provinceRepository")
        .method(
            "__construct(\
                 RepositoryInterface $zoneMemberRepository, RepositoryInterface \
                 $provinceRepository)",
            constructor,
        )
        .method("isDeletable(CountryInterface $country): bool", is_deletable)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("zoneMemberRepository", args[0].clone())?;
    this.set("provinceRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `isDeletable()`.
fn is_deletable(this: &Value, args: &[Value]) -> Outcome {
    let country = &args[0];
    let provinces = this.get("provinceRepository")?.call(
        "findBy",
        &[&Value::from(php_array!["country" => country.clone()])],
    )?;
    let country_provinces_codes = country
        .call("getProvinces", &[])?
        .call(
            "map",
            &[&php::closure(move |args| {
                let province = &args[0];
                province.call("getCode", &[])
            })],
        )?
        .call("getValues", &[])?;
    let provinces_codes = collection::from(&provinces)?
        .call(
            "map",
            &[&php::closure(move |args| {
                let province = &args[0];
                province.call("getCode", &[])
            })],
        )?
        .call("getValues", &[])?;
    let provinces_codes_to_delete = php::array_diff(&[&provinces_codes, &country_provinces_codes])?;
    let zone_member = this.get("zoneMemberRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => provinces_codes_to_delete.clone()],
        )],
    )?;
    Ok(Value::from(zone_member.is_null()))
}
