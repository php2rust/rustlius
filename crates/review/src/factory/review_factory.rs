//! `ReviewFactory`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Factory/ReviewFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Review\Factory\ReviewFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Review\Factory\ReviewFactoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .import(&[
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Component\Review\Model\ReviewableInterface",
            r"Sylius\Component\Review\Model\ReviewerInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $factory")
        .method("__construct(FactoryInterface $factory)", constructor)
        .method("createNew(): ReviewInterface", create_new)
        .method(
            "createForSubject(ReviewableInterface $subject): ReviewInterface",
            create_for_subject,
        )
        .method(
            "createForSubjectWithReviewer(\
                 ReviewableInterface $subject, ?ReviewerInterface $reviewer): ReviewInterface",
            create_for_subject_with_reviewer,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `createNew()`.
fn create_new(this: &Value, _: &[Value]) -> Outcome {
    this.get("factory")?.call("createNew", &[])
}

/// `createForSubject()`.
fn create_for_subject(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let review = this.get("factory")?.call("createNew", &[])?;
    review.call("setReviewSubject", &[subject])?;
    Ok(review)
}

/// `createForSubjectWithReviewer()`.
fn create_for_subject_with_reviewer(this: &Value, args: &[Value]) -> Outcome {
    let subject = &args[0];
    let reviewer = &args[1];
    let review = this.call("createForSubject", &[subject])?;
    review.call("setAuthor", &[reviewer])?;
    Ok(review)
}
