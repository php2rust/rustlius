//! `SelectAttributeChoicesCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/AttributeType/Configuration/SelectAttributeChoicesCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\AttributeType\Configuration\SelectAttributeChoicesCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeChoicesCollectionType")
.method("getParent(): string", get_parent)
.method("getBlockPrefix(): string", get_block_prefix)
.register();
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_select_attribute_choices_collection".into())
}
