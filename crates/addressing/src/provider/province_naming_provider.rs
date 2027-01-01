//! `ProvinceNamingProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Provider/ProvinceNamingProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Provider\ProvinceNamingProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Addressing\Provider\ProvinceNamingProviderInterface"])
        .import(&[
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $provinceRepository")
        .method(
            "__construct(RepositoryInterface $provinceRepository)",
            constructor,
        )
        .method("getName(AddressInterface $address): string", get_name)
        .method(
            "getAbbreviation(AddressInterface $address): string",
            get_abbreviation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("provinceRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `getName()`.
fn get_name(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    if !address.call("getProvinceName", &[])?.is_null() {
        return address.call("getProvinceName", &[]);
    }
    if address.call("getProvinceCode", &[])?.is_null() {
        return Ok("".into());
    }
    let province = this.get("provinceRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => address.call("getProvinceCode", &[])?],
        )],
    )?;
    assert::not_null(&[
        &province,
        &php::sprintf(&[
            &Value::from("Province with code \"%s\" not found."),
            &address.call("getProvinceCode", &[])?,
        ])?,
    ])?;
    province.call("getName", &[])
}

/// `getAbbreviation()`.
fn get_abbreviation(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    if !address.call("getProvinceName", &[])?.is_null() {
        return address.call("getProvinceName", &[]);
    }
    if address.call("getProvinceCode", &[])?.is_null() {
        return Ok("".into());
    }
    let province = this.get("provinceRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["code" => address.call("getProvinceCode", &[])?],
        )],
    )?;
    assert::not_null(&[
        &province,
        &php::sprintf(&[
            &Value::from("Province with code \"%s\" not found."),
            &address.call("getProvinceCode", &[])?,
        ])?,
    ])?;
    Ok(match province.call("getAbbreviation", &[])? {
        value if value.is_truthy() => value,
        _ => province.call("getName", &[])?,
    })
}
