//! `SequentialOrderNumberGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/NumberGenerator/SequentialOrderNumberGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\NumberGenerator\SequentialOrderNumberGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\OrderBundle\NumberGenerator\OrderNumberGeneratorInterface"])
        .import(&[
            r"Sylius\Component\Order\Model\OrderInterface",
            r"Sylius\Component\Order\Model\OrderSequenceInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private RepositoryInterface $sequenceRepository")
        .property("private FactoryInterface $sequenceFactory")
        .property("private int $startNumber")
        .property("private int $numberLength")
        .method(
            "__construct(\
                 RepositoryInterface $sequenceRepository, FactoryInterface $sequenceFactory, \
                 int $startNumber = 1, int $numberLength = 9)",
            constructor,
        )
        .method("generate(OrderInterface $order): string", generate)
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
    this.set("startNumber", args[2].clone())?;
    this.set("numberLength", args[3].clone())?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, _: &[Value]) -> Outcome {
    let sequence = this.call("getSequence", &[])?;
    let number = this.call("generateNumber", &[&sequence.call("getIndex", &[])?])?;
    sequence.call("incrementIndex", &[])?;
    Ok(number)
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
    if sequence.is_null() {
        sequence = this.get("sequenceFactory")?.call("createNew", &[])?;
        this.get("sequenceRepository")?.call("add", &[&sequence])?;
    }
    Ok(sequence)
}
