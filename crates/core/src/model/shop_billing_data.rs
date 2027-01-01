//! `ShopBillingData`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/ShopBillingData.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\ShopBillingData";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Core\Model\ShopBillingDataInterface",
            r"Sylius\Resource\Model\ResourceInterface",
        ])
        .property("protected $id")
        .property("protected $company")
        .property("protected $taxId")
        .property("protected $countryCode")
        .property("protected $street")
        .property("protected $city")
        .property("protected $postcode")
        .getter("getId()", "id")
        .getter("getCompany(): ?string", "company")
        .setter("setCompany(?string $company): void", "company")
        .getter("getTaxId(): ?string", "taxId")
        .setter("setTaxId(?string $taxId): void", "taxId")
        .getter("getCountryCode(): ?string", "countryCode")
        .setter("setCountryCode(?string $countryCode): void", "countryCode")
        .getter("getStreet(): ?string", "street")
        .setter("setStreet(?string $street): void", "street")
        .getter("getCity(): ?string", "city")
        .setter("setCity(?string $city): void", "city")
        .getter("getPostcode(): ?string", "postcode")
        .setter("setPostcode(?string $postcode): void", "postcode")
        .register();
}
