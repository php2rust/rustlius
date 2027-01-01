//! `AverageRatingUpdater`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Updater/AverageRatingUpdater.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ReviewBundle\Updater\AverageRatingUpdater";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ReviewBundle\Updater\ReviewableRatingUpdaterInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Review\Calculator\ReviewableRatingCalculatorInterface",
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Component\Review\Model\ReviewableInterface",
        ])
        .property("private ReviewableRatingCalculatorInterface $averageRatingCalculator")
        .property("private ObjectManager $reviewSubjectManager")
        .method(
            "__construct(\
                 ReviewableRatingCalculatorInterface $averageRatingCalculator, ObjectManager \
                 $reviewSubjectManager)",
            constructor,
        )
        .method("update(ReviewableInterface $reviewSubject): void", update)
        .method(
            "updateFromReview(ReviewInterface $review): void",
            update_from_review,
        )
        .method(
            "private modifyReviewSubjectAverageRating(ReviewableInterface $reviewSubject): void",
            modify_review_subject_average_rating,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("averageRatingCalculator", args[0].clone())?;
    this.set("reviewSubjectManager", args[1].clone())?;
    Ok(Value::Null)
}

/// `update()`.
fn update(this: &Value, args: &[Value]) -> Outcome {
    let review_subject = &args[0];
    this.call("modifyReviewSubjectAverageRating", &[review_subject])?;
    Ok(Value::Null)
}

/// `updateFromReview()`.
fn update_from_review(this: &Value, args: &[Value]) -> Outcome {
    let review = &args[0];
    php::trigger_deprecation(&[
        &Value::from("sylius/review-bundle"),
        &Value::from("2.2"),
        &Value::from(
            "The \"%s()\" method is deprecated since Sylius 2.2 and will be removed in \
                 Sylius 3.0. Use state machine mechanism implemented by Symfony Workflow \
                 instead.",
        ),
        &Value::from(r"Sylius\Bundle\ReviewBundle\Updater\AverageRatingUpdater::updateFromReview"),
    ])?;
    this.call(
        "modifyReviewSubjectAverageRating",
        &[&review.call("getReviewSubject", &[])?],
    )?;
    Ok(Value::Null)
}

/// `modifyReviewSubjectAverageRating()`.
fn modify_review_subject_average_rating(this: &Value, args: &[Value]) -> Outcome {
    let review_subject = &args[0];
    let average_rating = this
        .get("averageRatingCalculator")?
        .call("calculate", &[review_subject])?;
    review_subject.call("setAverageRating", &[&average_rating])?;
    this.get("reviewSubjectManager")?.call("flush", &[])?;
    Ok(Value::Null)
}
