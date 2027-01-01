//! `ProductOptionRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductOptionRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductOptionRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductOptionRepository")
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
        ])
        .property("protected AssociationHydrator $associationHydrator")
        .method(
            "__construct(EntityManagerInterface $entityManager, ClassMetadata $class)",
            constructor,
        )
        .method("findAll(): array", find_all)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let class = &args[1];
    this.call_of(
        r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductOptionRepository",
        "__construct",
        &[entity_manager, class],
    )?;
    this.set(
        "associationHydrator",
        construct(
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            &[entity_manager, class],
        )?,
    )?;
    Ok(Value::Null)
}

/// `findAll()`.
fn find_all(this: &Value, _: &[Value]) -> Outcome {
    let product_options = this.call_of(
        r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductOptionRepository",
        "findAll",
        &[],
    )?;
    this.get("associationHydrator")?.call(
        "hydrateAssociation",
        &[&product_options, &Value::from("translations")],
    )?;
    Ok(product_options)
}
