//! `ReviewChangeListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/EventListener/ReviewChangeListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ReviewBundle\EventListener\ReviewChangeListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\Event\LifecycleEventArgs",
            r"Sylius\Bundle\ReviewBundle\Updater\ReviewableRatingUpdaterInterface",
        ])
        .property("private ReviewableRatingUpdaterInterface $averageRatingUpdater")
        .method(
            "__construct(ReviewableRatingUpdaterInterface $averageRatingUpdater)",
            constructor,
        )
        .method("postPersist(LifecycleEventArgs $args): void", post_persist)
        .method("postUpdate(LifecycleEventArgs $args): void", post_update)
        .method("preRemove(LifecycleEventArgs $args): void", pre_remove)
        .method(
            "recalculateSubjectRating(LifecycleEventArgs $args): void",
            recalculate_subject_rating,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("averageRatingUpdater", args[0].clone())?;
    Ok(Value::Null)
}

/// `postPersist()`.
fn post_persist(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    this.call("recalculateSubjectRating", &[args_])?;
    Ok(Value::Null)
}

/// `postUpdate()`.
fn post_update(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    this.call("recalculateSubjectRating", &[args_])?;
    Ok(Value::Null)
}

/// `preRemove()`.
fn pre_remove(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    this.call("recalculateSubjectRating", &[args_])?;
    Ok(Value::Null)
}

/// `recalculateSubjectRating()`.
fn recalculate_subject_rating(this: &Value, args: &[Value]) -> Outcome {
    let args_ = &args[0];
    let subject = args_.call("getObject", &[])?;
    if !subject.is_a(r"Sylius\Component\Review\Model\ReviewInterface") {
        return Ok(Value::Null);
    }
    let review_subject = subject.call("getReviewSubject", &[])?;
    if args_.is_a(r"Doctrine\ORM\Event\PreRemoveEventArgs") {
        review_subject.call("removeReview", &[&subject])?;
    }
    this.get("averageRatingUpdater")?
        .call("update", &[&review_subject])?;
    Ok(Value::Null)
}
