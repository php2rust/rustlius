//! `ArchivingPromotionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator/ArchivingPromotionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Applicator\ArchivingPromotionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ApiBundle\Applicator\ArchivingPromotionApplicatorInterface"])
        .import(&[
            r"Psr\Clock\ClockInterface",
            r"Sylius\Component\Core\Model\PromotionInterface",
        ])
        .property("private ClockInterface $calendar")
        .method("__construct(ClockInterface $calendar)", constructor)
        .method(
            "archive(PromotionInterface $data): PromotionInterface",
            archive,
        )
        .method(
            "restore(PromotionInterface $data): PromotionInterface",
            restore,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("calendar", args[0].clone())?;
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
            &[&this.get("calendar")?.call("now", &[])?],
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
