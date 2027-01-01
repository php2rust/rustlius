//! `ProductAttribute`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductAttribute.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductAttribute";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Attribute\Model\Attribute")
        .implements(&[r"Sylius\Component\Product\Model\ProductAttributeInterface"])
        .import(&[r"Sylius\Component\Attribute\Model\AttributeTranslationInterface"])
        .method(
            "getNameByLocaleCode(string $localeCode): string",
            get_name_by_locale_code,
        )
        .method(
            "protected createTranslation(): AttributeTranslationInterface",
            create_translation,
        )
        .register();
}

/// `getNameByLocaleCode()`.
fn get_name_by_locale_code(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let translation = this.call("getTranslation", &[locale_code])?;
    translation.call("getName", &[])
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Sylius\Component\Product\Model\ProductAttributeTranslation",
        &[],
    )
}
