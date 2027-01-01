//! `EntityEncryptionListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PaymentBundle/Listener/EntityEncryptionListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PaymentBundle\Listener\EntityEncryptionListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Doctrine\ORM\Event\OnFlushEventArgs",
            r"Doctrine\ORM\Event\PostFlushEventArgs",
            r"Doctrine\ORM\Event\PostLoadEventArgs",
            r"Doctrine\ORM\UnitOfWork",
            r"Sylius\Component\Payment\Encryption\EntityEncrypterInterface",
        ])
        .property("protected readonly EntityEncrypterInterface $entityEncrypter")
        .property("protected readonly string $entityClass")
        .method(
            "__construct(EntityEncrypterInterface $entityEncrypter, string $entityClass)",
            constructor,
        )
        .method("onFlush(OnFlushEventArgs $args): void", on_flush)
        .method("postFlush(PostFlushEventArgs $args): void", post_flush)
        .method("postLoad(PostLoadEventArgs $args): void", post_load)
        .method(
            "protected encryptEntities(\
                 array $entities, EntityManagerInterface $entityManager, UnitOfWork \
                 $unitOfWork): void",
            encrypt_entities,
        )
        .method(
            "protected decryptEntities(array $entities): void",
            decrypt_entities,
        )
        .method("protected supports(mixed $entity): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityEncrypter", args[0].clone())?;
    this.set("entityClass", args[1].clone())?;
    Ok(Value::Null)
}

/// `onFlush()`.
fn on_flush(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    let entity_manager = args_.call("getObjectManager", &[])?;
    assert::is_instance_of(&[
        &entity_manager,
        &Value::from(r"Doctrine\ORM\EntityManagerInterface"),
    ])?;
    let unit_of_work = entity_manager.call("getUnitOfWork", &[])?;
    this.call(
        "encryptEntities",
        &[
            &unit_of_work.call("getScheduledEntityInsertions", &[])?,
            &entity_manager,
            &unit_of_work,
        ],
    )?;
    this.call(
        "encryptEntities",
        &[
            &unit_of_work.call("getScheduledEntityUpdates", &[])?,
            &entity_manager,
            &unit_of_work,
        ],
    )?;
    Ok(Value::Null)
}

/// `postFlush()`.
fn post_flush(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    let entity_manager = args_.call("getObjectManager", &[])?;
    assert::is_instance_of(&[
        &entity_manager,
        &Value::from(r"Doctrine\ORM\EntityManagerInterface"),
    ])?;
    let unit_of_work = entity_manager.call("getUnitOfWork", &[])?;
    let entities_to_be_decrypted = match unit_of_work
        .call("getIdentityMap", &[])?
        .item(&this.get("entityClass")?)?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if !same(&Value::from(PhpArray::new()), &entities_to_be_decrypted) {
        this.call("decryptEntities", &[&entities_to_be_decrypted])?;
    }
    Ok(Value::Null)
}

/// `postLoad()`.
fn post_load(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    this.call(
        "decryptEntities",
        &[&Value::from(php_array![args_.call("getObject", &[])?])],
    )?;
    Ok(Value::Null)
}

/// `encryptEntities()`.
fn encrypt_entities(this: &Value, args: &[Value]) -> Outcome {
    let entities = &args[0];
    let entity_manager = &args[1];
    let unit_of_work = &args[2];
    for (_, entity) in entities.pairs()? {
        if !this.call("supports", &[&entity])?.is_truthy() {
            continue;
        }
        this.get("entityEncrypter")?.call("encrypt", &[&entity])?;
        let metadata = entity_manager.call("getClassMetadata", &[&php::get_class(&[&entity])?])?;
        unit_of_work.call("recomputeSingleEntityChangeSet", &[&metadata, &entity])?;
    }
    Ok(Value::Null)
}

/// `decryptEntities()`.
fn decrypt_entities(this: &Value, args: &[Value]) -> Outcome {
    let entities = &args[0];
    for (_, entity) in entities.pairs()? {
        if !this.call("supports", &[&entity])?.is_truthy() {
            continue;
        }
        this.get("entityEncrypter")?.call("decrypt", &[&entity])?;
    }
    Ok(Value::Null)
}

/// `supports()`.
fn supports(this: &Value, args: &[Value]) -> Outcome {
    let entity = &args[0];
    php::is_a(&[entity, &this.get("entityClass")?, &Value::from(true)])
}
