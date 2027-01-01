//! `ReviewerReviewsRemover`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Remover/ReviewerReviewsRemover.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Remover\ReviewerReviewsRemover";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Remover\ReviewerReviewsRemoverInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\ReviewBundle\Updater\ReviewableRatingUpdaterInterface",
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Component\Review\Model\ReviewerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        ])
        .property("private RepositoryInterface $reviewRepository")
        .property("private ObjectManager $reviewManager")
        .property("private ReviewableRatingUpdaterInterface $averageRatingUpdater")
        .method(
            "__construct(\
                 RepositoryInterface $reviewRepository, ObjectManager $reviewManager, \
                 ReviewableRatingUpdaterInterface $averageRatingUpdater)",
            constructor,
        )
        .method(
            "removeReviewerReviews(ReviewerInterface $author): void",
            remove_reviewer_reviews,
        )
        .method(
            "private removeReviewsAndExtractSubject(\
                 ReviewInterface $review, array $reviewSubjectsToRecalculate): array",
            remove_reviews_and_extract_subject,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("reviewRepository", args[0].clone())?;
    this.set("reviewManager", args[1].clone())?;
    this.set("averageRatingUpdater", args[2].clone())?;
    Ok(Value::Null)
}

/// `removeReviewerReviews()`.
fn remove_reviewer_reviews(this: &Value, args: &[Value]) -> Outcome {
    let author = &args[0];
    let mut review_subjects_to_recalculate = Value::from(PhpArray::new());
    for (_, review) in this
        .get("reviewRepository")?
        .call(
            "findBy",
            &[&Value::from(php_array!["author" => author.clone()])],
        )?
        .pairs()?
    {
        review_subjects_to_recalculate = this.call(
            "removeReviewsAndExtractSubject",
            &[&review, &review_subjects_to_recalculate],
        )?;
    }
    this.get("reviewManager")?.call("flush", &[])?;
    for (_, review_subject) in review_subjects_to_recalculate.pairs()? {
        this.get("averageRatingUpdater")?
            .call("update", &[&review_subject])?;
    }
    Ok(Value::Null)
}

/// `removeReviewsAndExtractSubject()`.
fn remove_reviews_and_extract_subject(this: &Value, args: &[Value]) -> Outcome {
    let review = &args[0];
    let mut review_subjects_to_recalculate = args[1].clone();
    let review_subject = review.call("getReviewSubject", &[])?;
    if !php::in_array(&[&review_subject, &review_subjects_to_recalculate])?.is_truthy() {
        php::assign(
            &mut review_subjects_to_recalculate,
            &[None],
            review_subject.clone(),
        )?;
    }
    this.get("reviewManager")?.call("remove", &[review])?;
    Ok(review_subjects_to_recalculate)
}
