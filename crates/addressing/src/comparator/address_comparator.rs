//! `AddressComparator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Addressing/Comparator/AddressComparator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Addressing\Comparator\AddressComparator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Addressing\Comparator\AddressComparatorInterface"])
        .import(&[r"Sylius\Component\Addressing\Model\AddressInterface"])
        .method(
            "equal(AddressInterface $firstAddress, AddressInterface $secondAddress): bool",
            equal,
        )
        .method(
            "private normalizeAddress(AddressInterface $address): array",
            normalize_address,
        )
        .register();
}

/// `equal()`.
fn equal(this: &Value, args: &[Value]) -> Outcome {
    let first_address = &args[0];
    let second_address = &args[1];
    Ok(Value::from(same(
        &this.call("normalizeAddress", &[first_address])?,
        &this.call("normalizeAddress", &[second_address])?,
    )))
}

/// `normalizeAddress()`.
fn normalize_address(_: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    php::array_map(&[
        &php::closure(move |args| {
            let value = &args[0];
            php::mb_strtolower(&[&php::trim(&[&php::strval(value)?])?])
        }),
        &Value::from(php_array![
            address.call("getCity", &[])?,
            address.call("getCompany", &[])?,
            address.call("getCountryCode", &[])?,
            address.call("getFirstName", &[])?,
            address.call("getLastName", &[])?,
            address.call("getPhoneNumber", &[])?,
            address.call("getPostcode", &[])?,
            address.call("getProvinceCode", &[])?,
            address.call("getProvinceName", &[])?,
            address.call("getStreet", &[])?
        ]),
    ])
}
