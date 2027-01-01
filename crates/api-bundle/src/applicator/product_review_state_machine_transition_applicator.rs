//! `ProductReviewStateMachineTransitionApplicator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Applicator/ProductReviewStateMachineTransitionApplicator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\Applicator\ProductReviewStateMachineTransitionApplicator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\ApiBundle\Applicator\ProductReviewStateMachineTransitionApplicatorInterface"])
.import(&[r"Sylius\Abstraction\StateMachine\StateMachineInterface", r"Sylius\Component\Review\Model\ReviewInterface"])
.property("private StateMachineInterface $stateMachine")
.method("__construct(StateMachineInterface $stateMachine)", constructor)
.method("accept(ReviewInterface $data): ReviewInterface", accept)
.method("reject(ReviewInterface $data): ReviewInterface", reject)
.method("private applyTransition(ReviewInterface $review, string $transition): void", apply_transition)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("stateMachine", args[0].clone())?;
    Ok(Value::Null)
}

/// `accept()`.
fn accept(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.call("applyTransition", &[data, &Value::from("accept")])?;
    Ok(data.clone())
}

/// `reject()`.
fn reject(this: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    this.call("applyTransition", &[data, &Value::from("reject")])?;
    Ok(data.clone())
}

/// `applyTransition()`.
fn apply_transition(this: &Value, args: &[Value]) -> Outcome {
    let review = &args[0];
    let transition = &args[1];
    if same(
        &Value::from(false),
        &this.get("stateMachine")?.call(
            "can",
            &[review, &Value::from("sylius_product_review"), transition],
        )?,
    ) {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\StateMachineTransitionFailedException",
            &[&php::sprintf(&[
                &Value::from("Cannot %s  the product review."),
                transition,
            ])?],
        )?);
    }
    this.get("stateMachine")?.call(
        "apply",
        &[review, &Value::from("sylius_product_review"), transition],
    )?;
    Ok(Value::Null)
}
