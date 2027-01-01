//! `Review`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Review/Model/Review.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Review\Model\Review";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .property("protected $id")
        .property("protected $title")
        .property("protected $rating")
        .property("protected $comment")
        .property("protected $author")
        .property("protected $status = 'new'")
        .property("protected $reviewSubject")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getTitle(): ?string", "title")
        .setter("setTitle(?string $title): void", "title")
        .getter("getRating(): ?int", "rating")
        .setter("setRating(?int $rating): void", "rating")
        .getter("getComment(): ?string", "comment")
        .setter("setComment(?string $comment): void", "comment")
        .getter("getAuthor(): ?ReviewerInterface", "author")
        .setter("setAuthor(?ReviewerInterface $author): void", "author")
        .getter("getStatus(): ?string", "status")
        .setter("setStatus(?string $status): void", "status")
        .getter("getReviewSubject(): ?ReviewableInterface", "reviewSubject")
        .setter(
            "setReviewSubject(?ReviewableInterface $reviewSubject): void",
            "reviewSubject",
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    Ok(Value::Null)
}
