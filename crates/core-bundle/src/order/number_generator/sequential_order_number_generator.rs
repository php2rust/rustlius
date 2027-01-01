//! `SequentialOrderNumberGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Order/NumberGenerator/SequentialOrderNumberGenerator.php

use orm_object::manager::{OPTIMISTIC, PESSIMISTIC_WRITE};
use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Order\NumberGenerator\SequentialOrderNumberGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\NumberGenerator\OrderNumberGeneratorInterface"])
        .import(&[
            r"Doctrine\ORM\EntityManagerInterface",
            r"Sylius\Component\Core\Model\OrderSequenceInterface",
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private RepositoryInterface $sequenceRepository")
        .property("private FactoryInterface $sequenceFactory")
        .property("private EntityManagerInterface $sequenceManager")
        .property("private int $startNumber")
        .property("private int $numberLength")
        .method(
            "__construct(\
                 RepositoryInterface $sequenceRepository, FactoryInterface $sequenceFactory, \
                 EntityManagerInterface $sequenceManager, int $startNumber = 1, int \
                 $numberLength = 9)",
            constructor,
        )
        .method("generate(OrderInterface $order): string", generate)
        .method(
            "private lockForUpdate(OrderSequenceInterface $sequence): void",
            lock_for_update,
        )
        .method(
            "private generateNumber(int $index): string",
            generate_number,
        )
        .method(
            "private getSequence(): OrderSequenceInterface",
            get_sequence,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("sequenceRepository", args[0].clone())?;
    this.set("sequenceFactory", args[1].clone())?;
    this.set("sequenceManager", args[2].clone())?;
    this.set("startNumber", args[3].clone())?;
    this.set("numberLength", args[4].clone())?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, _: &[Value]) -> Outcome {
    let sequence = this.call("getSequence", &[])?;
    if this
        .get("sequenceManager")?
        .call("getConnection", &[])?
        .call("isTransactionActive", &[])?
        .is_truthy()
    {
        this.call("lockForUpdate", &[&sequence])?;
    } else {
        this.get("sequenceManager")?.call(
            "lock",
            &[
                &sequence,
                &Value::from(OPTIMISTIC),
                &sequence.call("getVersion", &[])?,
            ],
        )?;
    }
    let number = this.call("generateNumber", &[&sequence.call("getIndex", &[])?])?;
    sequence.call("incrementIndex", &[])?;
    Ok(number)
}

/// `lockForUpdate()`.
fn lock_for_update(this: &Value, args: &[Value]) -> Outcome {
    let sequence = &args[0];
    let original_data = this
        .get("sequenceManager")?
        .call("getUnitOfWork", &[])?
        .call("getOriginalEntityData", &[sequence])?;
    if !same(
        &match original_data.item(&Value::from("index"))? {
            Value::Null => Value::Null,
            value => value,
        },
        &sequence.call("getIndex", &[])?,
    ) {
        return Ok(Value::Null);
    }
    this.get("sequenceManager")?
        .call("refresh", &[sequence, &Value::from(PESSIMISTIC_WRITE)])?;
    Ok(Value::Null)
}

/// `generateNumber()`.
fn generate_number(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    let number = ops::add(&this.get("startNumber")?, index)?;
    php::str_pad(&[
        &php::strval(&number)?,
        &this.get("numberLength")?,
        &Value::from("0"),
        &Value::from(0),
    ])
}

/// `getSequence()`.
fn get_sequence(this: &Value, _: &[Value]) -> Outcome {
    let mut sequence = this
        .get("sequenceRepository")?
        .call("findOneBy", &[&Value::from(PhpArray::new())])?;
    if !sequence.is_null() {
        return Ok(sequence);
    }
    sequence = this.get("sequenceFactory")?.call("createNew", &[])?;
    this.get("sequenceManager")?.call("persist", &[&sequence])?;
    Ok(sequence)
}
