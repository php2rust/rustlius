//! `LocaleUsageChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/LocaleBundle/Checker/LocaleUsageChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\LocaleBundle\Checker\LocaleUsageChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\LocaleBundle\Checker\LocaleUsageCheckerInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Metadata\RegistryInterface",
        ])
        .property("private RepositoryInterface $localeRepository")
        .property("private RegistryInterface $resourceRegistry")
        .property("private EntityManagerInterface $entityManager")
        .method(
            "__construct(\
                 RepositoryInterface $localeRepository, RegistryInterface $resourceRegistry, \
                 EntityManagerInterface $entityManager)",
            constructor,
        )
        .method("isUsed(string $localeCode): bool", is_used)
        .method(
            "private getTranslationEntityInterfaces(): array",
            get_translation_entity_interfaces,
        )
        .method(
            "private isLocaleUsedByTranslation(\
                 string $translationEntityInterface, string $localeCode): bool",
            is_locale_used_by_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("localeRepository", args[0].clone())?;
    this.set("resourceRegistry", args[1].clone())?;
    this.set("entityManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `isUsed()`.
fn is_used(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let locale = this.get("localeRepository")?.call(
        "findOneBy",
        &[&Value::from(php_array!["code" => locale_code.clone()])],
    )?;
    if locale.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Locale\Context\LocaleNotFoundException",
            &[],
        )?);
    }
    let translation_entity_interfaces = this.call("getTranslationEntityInterfaces", &[])?;
    for (_, entity_interface) in translation_entity_interfaces.pairs()? {
        if this
            .call(
                "isLocaleUsedByTranslation",
                &[&entity_interface, locale_code],
            )?
            .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `getTranslationEntityInterfaces()`.
fn get_translation_entity_interfaces(this: &Value, _: &[Value]) -> Outcome {
    let mut translation_entity_interfaces = Value::from(PhpArray::new());
    for (_, resource) in this.get("resourceRegistry")?.call("getAll", &[])?.pairs()? {
        let resource_parameters = resource.call("getParameters", &[])?;
        if resource_parameters
            .item(&Value::from("translation"))?
            .item(&Value::from("classes"))?
            .has_item(&Value::from("interface"))?
        {
            php::assign(
                &mut translation_entity_interfaces,
                &[None],
                resource_parameters
                    .item(&Value::from("translation"))?
                    .item(&Value::from("classes"))?
                    .item(&Value::from("interface"))?,
            )?;
        }
    }
    Ok(translation_entity_interfaces)
}

/// `isLocaleUsedByTranslation()`.
fn is_locale_used_by_translation(this: &Value, args: &[Value]) -> Outcome {
    let translation_entity_interface = &args[0];
    let locale_code = &args[1];
    let repository = this
        .get("entityManager")?
        .call("getRepository", &[translation_entity_interface])?;
    Ok(Value::from(ops::less(
        &Value::from(0),
        &repository.call(
            "count",
            &[&Value::from(php_array!["locale" => locale_code.clone()])],
        )?,
    )))
}
