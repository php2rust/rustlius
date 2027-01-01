//! `ArchivingShippingMethodApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator/ArchivingShippingMethodApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Applicator\ArchivingShippingMethodApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ApiBundle\Applicator\ArchivingShippingMethodApplicatorInterface",
        ])
        .import(&[
            r"Sylius\Component\Core\Model\ShippingMethodInterface",
            r"Symfony\Component\Clock\ClockInterface",
        ])
        .property("private ClockInterface $clock")
        .method("__construct(ClockInterface $clock)", constructor)
        .method(
            "archive(ShippingMethodInterface $data): ShippingMethodInterface",
            archive,
        )
        .method(
            "restore(ShippingMethodInterface $data): ShippingMethodInterface",
            restore,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("clock", args[0].clone())?;
    Ok(Value::Null)
}

/// `archive()`.
fn archive(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    data.call(
        "setArchivedAt",
        &[&call_static(
            "DateTime",
            "createFromImmutable",
            &[&this.get("clock")?.call("now", &[])?],
        )?],
    )?;
    Ok(data.clone())
}

/// `restore()`.
fn restore(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    data.call("setArchivedAt", &[&Value::Null])?;
    Ok(data.clone())
}
