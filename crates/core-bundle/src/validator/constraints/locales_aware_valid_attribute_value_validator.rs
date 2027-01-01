//! `LocalesAwareValidAttributeValueValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/LocalesAwareValidAttributeValueValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\LocalesAwareValidAttributeValueValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Resource\Translation\Provider\TranslationLocaleProviderInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private ServiceRegistryInterface $attributeTypeRegistry")
        .property("private TranslationLocaleProviderInterface $localeProvider")
        .method(
            "__construct(\
                 ServiceRegistryInterface $attributeTypeRegistry, \
                 TranslationLocaleProviderInterface $localeProvider)",
            constructor,
        )
        .method(
            "validate(mixed $value, Constraint $constraint): void",
            validate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("attributeTypeRegistry", args[0].clone())?;
    this.set("localeProvider", args[1].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Component\Attribute\Model\AttributeValueInterface"),
    ])?;
    let default_locale = this
        .get("localeProvider")?
        .call("getDefaultLocaleCode", &[])?;
    let mut configuration = value
        .call("getAttribute", &[])?
        .call("getConfiguration", &[])?;
    if same(&default_locale, &value.call("getLocaleCode", &[])?) {
        configuration =
            php::array_merge(&[&configuration, &Value::from(php_array!["required" => true])])?;
    }
    let attribute_type = this
        .get("attributeTypeRegistry")?
        .call("get", &[&value.call("getType", &[])?])?;
    attribute_type.call("validate", &[value, &this.get("context")?, &configuration])?;
    Ok(Value::Null)
}
