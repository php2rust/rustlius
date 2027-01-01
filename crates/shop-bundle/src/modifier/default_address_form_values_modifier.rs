//! `DefaultAddressFormValuesModifier`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Modifier/DefaultAddressFormValuesModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Modifier\DefaultAddressFormValuesModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ShopBundle\Modifier\AddressFormValuesModifierInterface"])
        .import(&[r"Sylius\Component\Addressing\Model\AddressInterface"])
        .method(
            "modify(array $addressData, AddressInterface $address): array",
            modify,
        )
        .register();
}

/// `modify()`.
fn modify(_: &Value, args: &[Value]) -> Outcome {
    let mut address_data = args[0].clone();
    let address = &args[1];
    php::assign(
        &mut address_data,
        &[Some("firstName".into())],
        address.call("getFirstName", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("lastName".into())],
        address.call("getLastName", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("phoneNumber".into())],
        address.call("getPhoneNumber", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("company".into())],
        address.call("getCompany", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("countryCode".into())],
        address.call("getCountryCode", &[])?,
    )?;
    if !address.call("getProvinceCode", &[])?.is_null() {
        php::assign(
            &mut address_data,
            &[Some("provinceCode".into())],
            address.call("getProvinceCode", &[])?,
        )?;
    }
    if !address.call("getProvinceName", &[])?.is_null() {
        php::assign(
            &mut address_data,
            &[Some("provinceName".into())],
            address.call("getProvinceName", &[])?,
        )?;
    }
    php::assign(
        &mut address_data,
        &[Some("street".into())],
        address.call("getStreet", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("city".into())],
        address.call("getCity", &[])?,
    )?;
    php::assign(
        &mut address_data,
        &[Some("postcode".into())],
        address.call("getPostcode", &[])?,
    )?;
    Ok(address_data)
}
