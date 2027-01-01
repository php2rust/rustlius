//! `AverageRatingCalculator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Calculator/AverageRatingCalculator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Review\Calculator\AverageRatingCalculator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Review\Calculator\ReviewableRatingCalculatorInterface"])
        .import(&[r"Sylius\Component\Review\Model\ReviewableInterface"])
        .method(
            "calculate(ReviewableInterface $reviewable): float",
            calculate,
        )
        .register();
}

/// `calculate()`.
fn calculate(_: &Value, args: &[Value]) -> Outcome {
    let reviewable = &args[0];
    let mut sum = Value::from(0);
    let mut reviews_number = Value::from(0);
    let reviews = reviewable.call("getReviews", &[])?;
    for (_, review) in reviews.pairs()? {
        if same(&Value::from("accepted"), &review.call("getStatus", &[])?) {
            reviews_number = ops::add(&reviews_number, &Value::from(1))?;
            sum = ops::add(&sum, &review.call("getRating", &[])?)?;
        }
    }
    Ok(if same(&Value::from(0), &reviews_number) {
        Value::from(0)
    } else {
        ops::div(&sum, &reviews_number)?
    })
}
