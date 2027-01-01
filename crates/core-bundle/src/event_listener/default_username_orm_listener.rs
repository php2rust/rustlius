//! `DefaultUsernameORMListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/DefaultUsernameORMListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\DefaultUsernameORMListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Event\OnFlushEventArgs",
            r"Doctrine\ORM\UnitOfWork",
        ])
        .method(
            "onFlush(OnFlushEventArgs $onFlushEventArgs): void",
            on_flush,
        )
        .method(
            "private processEntities(\
                 array $entities, EntityManagerInterface $entityManager, UnitOfWork \
                 $unitOfWork): void",
            process_entities,
        )
        .register();
}

/// `onFlush()`.
fn on_flush(this: &Value, args: &[Value]) -> Outcome {
    let on_flush_event_args = &args[0];
    let entity_manager = on_flush_event_args.call("getObjectManager", &[])?;
    let unit_of_work = entity_manager.call("getUnitOfWork", &[])?;
    this.call(
        "processEntities",
        &[
            &unit_of_work.call("getScheduledEntityInsertions", &[])?,
            &entity_manager,
            &unit_of_work,
        ],
    )?;
    this.call(
        "processEntities",
        &[
            &unit_of_work.call("getScheduledEntityUpdates", &[])?,
            &entity_manager,
            &unit_of_work,
        ],
    )?;
    Ok(Value::Null)
}

/// `processEntities()`.
fn process_entities(_: &Value, args: &[Value]) -> Outcome {
    let entities = &args[0];
    let entity_manager = &args[1];
    let unit_of_work = &args[2];
    for (_, entity) in entities.pairs()? {
        let user;
        let customer;
        if !entity.is_a(r"Sylius\Component\Core\Model\ShopUserInterface")
            && !entity.is_a(r"Sylius\Component\Core\Model\CustomerInterface")
        {
            continue;
        }
        if entity.is_a(r"Sylius\Component\Core\Model\ShopUserInterface") {
            user = entity.clone();
            customer = user.call("getCustomer", &[])?;
        } else {
            customer = entity.clone();
            user = customer.call("getUser", &[])?;
        }
        if !customer.is_truthy() || !user.is_truthy() {
            continue;
        }
        if same(
            &customer.call("getEmail", &[])?,
            &user.call("getUsername", &[])?,
        ) && same(
            &customer.call("getEmailCanonical", &[])?,
            &user.call("getUsernameCanonical", &[])?,
        ) {
            continue;
        }
        user.call("setUsername", &[&customer.call("getEmail", &[])?])?;
        user.call(
            "setUsernameCanonical",
            &[&customer.call("getEmailCanonical", &[])?],
        )?;
        let user_metadata = entity_manager.call("getClassMetadata", &[&php::class_of(&user)])?;
        unit_of_work.call("recomputeSingleEntityChangeSet", &[&user_metadata, &user])?;
    }
    Ok(Value::Null)
}
