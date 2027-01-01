//! `Country`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Model/Country.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Model\Country";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Addressing\Model\CountryInterface",
            "Stringable",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
        ])
        .uses(resource::model::toggleable::toggleable)
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $code")
        .property("protected $provinces")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("getName(?string $locale = null): ?string", get_name)
        .getter("getProvinces(): Collection", "provinces")
        .not_empty("hasProvinces(): bool", "provinces")
        .method(
            "addProvince(ProvinceInterface $province): void",
            add_province,
        )
        .method(
            "removeProvince(ProvinceInterface $province): void",
            remove_province,
        )
        .contains(
            "hasProvince(ProvinceInterface $province): bool",
            "provinces",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("provinces", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&match this.call("getName", &[])? {
        Value::Null => this.call("getCode", &[])?,
        value => value,
    })
}

/// `getName()`.
fn get_name(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    Ok(if this.get("code")?.is_null() {
        Value::Null
    } else {
        intl::country(&[&this.get("code")?, locale])?
    })
}

/// `addProvince()`.
fn add_province(this: &Value, args: &[Value]) -> Outcome {
    let province = &args[0];
    if !this.call("hasProvince", &[province])?.is_truthy() {
        this.get("provinces")?.call("add", &[province])?;
        province.call("setCountry", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeProvince()`.
fn remove_province(this: &Value, args: &[Value]) -> Outcome {
    let province = &args[0];
    if this.call("hasProvince", &[province])?.is_truthy() {
        this.get("provinces")?.call("removeElement", &[province])?;
        province.call("setCountry", &[&Value::Null])?;
    }
    Ok(Value::Null)
}
