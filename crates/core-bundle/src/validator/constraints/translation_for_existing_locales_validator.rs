//! `TranslationForExistingLocalesValidator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Validator/Constraints/TranslationForExistingLocalesValidator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Validator\Constraints\TranslationForExistingLocalesValidator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Validator\ConstraintValidator")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Validator\Constraint",
        ])
        .property("private RepositoryInterface $localeRepository")
        .method(
            "__construct(RepositoryInterface $localeRepository)",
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
    this.set("localeRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `validate()`.
fn validate(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let constraint = &args[1];
    assert::is_instance_of(&[
        value,
        &Value::from(r"Sylius\Resource\Model\TranslatableInterface"),
    ])?;
    assert::is_instance_of(&[
        constraint,
        &Value::from(
            r"Sylius\Bundle\CoreBundle\Validator\Constraints\TranslationForExistingLocales",
        ),
    ])?;
    let locales = this.get("localeRepository")?.call("findAll", &[])?;
    if !locales.is_truthy() {
        return Ok(Value::Null);
    }
    let locale_codes = php::array_map(&[
        &php::closure(move |args| {
            let locale = &args[0];
            locale.call("getCode", &[])
        }),
        &locales,
    ])?;
    let translations = value.call("getTranslations", &[])?;
    for (key, translation) in translations.pairs()? {
        if !php::in_array(&[
            &translation.call("getLocale", &[])?,
            &locale_codes,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            this.get("context")?
                .call("buildViolation", &[&constraint.get("message")?])?
                .call(
                    "setParameter",
                    &[
                        &Value::from("%locales%"),
                        &php::implode(&[&Value::from(", "), &locale_codes])?,
                    ],
                )?
                .call(
                    "atPath",
                    &[&php::sprintf(&[&Value::from("translations[%s]"), &key])?],
                )?
                .call("addViolation", &[])?;
        }
    }
    Ok(Value::Null)
}
