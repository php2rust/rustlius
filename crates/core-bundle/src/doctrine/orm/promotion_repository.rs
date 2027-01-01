//! `PromotionRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/PromotionRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\PromotionRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\PromotionBundle\Doctrine\ORM\PromotionRepository")
        .implements(&[r"Sylius\Component\Core\Repository\PromotionRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Mapping\ClassMetadata",
            r"SyliusLabs\AssociationHydrator\AssociationHydrator",
            r"Sylius\Component\Channel\Model\ChannelInterface",
        ])
        .property("private AssociationHydrator $associationHydrator")
        .method(
            "__construct(EntityManagerInterface $entityManager, ClassMetadata $class)",
            constructor,
        )
        .method(
            "findActiveByChannel(ChannelInterface $channel): array",
            find_active_by_channel,
        )
        .method(
            "findActiveNonCouponBasedByChannel(ChannelInterface $channel): array",
            find_active_non_coupon_based_by_channel,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let class = &args[1];
    this.call_of(
        r"Sylius\Bundle\PromotionBundle\Doctrine\ORM\PromotionRepository",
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

/// `findActiveByChannel()`.
fn find_active_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let promotions = this
        .call(
            "filterByActive",
            &[&this.call("createQueryBuilder", &[&Value::from("o")])?],
        )?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "addOrderBy",
            &[&Value::from("o.priority"), &Value::from("DESC")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[&promotions, &Value::from(php_array!["rules"])],
    )?;
    Ok(promotions)
}

/// `findActiveNonCouponBasedByChannel()`.
fn find_active_non_coupon_based_by_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    let promotions = this
        .call(
            "filterByActive",
            &[&this.call("createQueryBuilder", &[&Value::from("o")])?],
        )?
        .call("andWhere", &[&Value::from(":channel MEMBER OF o.channels")])?
        .call("andWhere", &[&Value::from("o.couponBased = false")])?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call(
            "addOrderBy",
            &[&Value::from("o.priority"), &Value::from("DESC")],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[])?;
    this.get("associationHydrator")?.call(
        "hydrateAssociations",
        &[&promotions, &Value::from(php_array!["rules"])],
    )?;
    Ok(promotions)
}
