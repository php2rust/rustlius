//! `AddressMapper`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Mapper/AddressMapper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Mapper\AddressMapper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Mapper\AddressMapperInterface"])
        .import(&[r"Sylius\Component\Core\Model\AddressInterface"])
        .method(
            "mapExisting(\
                 AddressInterface $currentAddress, AddressInterface $targetAddress): \
                 AddressInterface",
            map_existing,
        )
        .register();
}

/// `mapExisting()`.
fn map_existing(_: &Value, args: &[Value]) -> Outcome {
    let current_address = &args[0];
    let target_address = &args[1];
    current_address.call(
        "setFirstName",
        &[&target_address.call("getFirstName", &[])?],
    )?;
    current_address.call("setLastName", &[&target_address.call("getLastName", &[])?])?;
    current_address.call("setCompany", &[&target_address.call("getCompany", &[])?])?;
    current_address.call("setStreet", &[&target_address.call("getStreet", &[])?])?;
    current_address.call(
        "setCountryCode",
        &[&target_address.call("getCountryCode", &[])?],
    )?;
    current_address.call("setCity", &[&target_address.call("getCity", &[])?])?;
    current_address.call("setPostcode", &[&target_address.call("getPostcode", &[])?])?;
    current_address.call(
        "setPhoneNumber",
        &[&target_address.call("getPhoneNumber", &[])?],
    )?;
    if !target_address.call("getProvinceCode", &[])?.is_null()
        || !target_address.call("getProvinceName", &[])?.is_null()
    {
        current_address.call(
            "setProvinceCode",
            &[&target_address.call("getProvinceCode", &[])?],
        )?;
        current_address.call(
            "setProvinceName",
            &[&target_address.call("getProvinceName", &[])?],
        )?;
    }
    Ok(current_address.clone())
}
