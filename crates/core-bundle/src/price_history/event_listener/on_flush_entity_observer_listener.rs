//! `OnFlushEntityObserverListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/PriceHistory/EventListener/OnFlushEntityObserverListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\PriceHistory\EventListener\OnFlushEntityObserverListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\Event\OnFlushEventArgs",
            r"Doctrine\ORM\UnitOfWork",
        ])
        .property("private iterable $entityObservers")
        .method("__construct(iterable $entityObservers)", constructor)
        .method("onFlush(OnFlushEventArgs $eventArgs): void", on_flush)
        .method(
            "private isEntityChanged(\
                 UnitOfWork $unitOfWork, object $entity, array $supportedFields): bool",
            is_entity_changed,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityObservers", args[0].clone())?;
    assert::all_implements_interface(&[
        &this.get("entityObservers")?,
        &Value::from(
            r"Sylius\Bundle\CoreBundle\PriceHistory\EntityObserver\EntityObserverInterface",
        ),
    ])?;
    Ok(Value::Null)
}

/// `onFlush()`.
fn on_flush(this: &Value, args: &[Value]) -> Outcome {
    let event_args = &args[0];
    let entity_manager = event_args.call("getObjectManager", &[])?;
    let unit_of_work = entity_manager.call("getUnitOfWork", &[])?;
    let scheduled_entities = php::array_merge(&[
        &unit_of_work.call("getScheduledEntityInsertions", &[])?,
        &unit_of_work.call("getScheduledEntityUpdates", &[])?,
    ])?;
    let mut at_least_one_entity_changed = Value::from(false);
    for (_, entity) in scheduled_entities.pairs()? {
        for (_, entity_observer) in this.get("entityObservers")?.pairs()? {
            if !entity_observer.call("supports", &[&entity])?.is_truthy()
                || !this
                    .call(
                        "isEntityChanged",
                        &[
                            &unit_of_work,
                            &entity,
                            &entity_observer.call("observedFields", &[])?,
                        ],
                    )?
                    .is_truthy()
            {
                continue;
            }
            at_least_one_entity_changed = Value::from(true);
            entity_observer.call("onChange", &[&entity])?;
        }
    }
    if at_least_one_entity_changed.is_truthy() {
        unit_of_work.call("computeChangeSets", &[])?;
    }
    Ok(Value::Null)
}

/// `isEntityChanged()`.
fn is_entity_changed(_: &Value, args: &[Value]) -> Outcome {
    let unit_of_work = &args[0];
    let entity = &args[1];
    let supported_fields = &args[2];
    let changed_fields = php::array_keys(&[&unit_of_work.call("getEntityChangeSet", &[entity])?])?;
    Ok(Value::from(!same(
        &Value::from(PhpArray::new()),
        &php::array_intersect(&[&changed_fields, supported_fields])?,
    )))
}
