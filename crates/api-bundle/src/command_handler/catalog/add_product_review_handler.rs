//! `AddProductReviewHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Catalog/AddProductReviewHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Catalog\AddProductReviewHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Catalog\AddProductReview",
            r"Sylius\Bundle\CoreBundle\Resolver\CustomerResolverInterface",
            r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
        ])
        .property("private FactoryInterface $productReviewFactory")
        .property("private RepositoryInterface $productReviewRepository")
        .property("private ProductRepositoryInterface $productRepository")
        .property("private CustomerResolverInterface $customerResolver")
        .method(
            "__construct(\
                 FactoryInterface $productReviewFactory, RepositoryInterface \
                 $productReviewRepository, ProductRepositoryInterface $productRepository, \
                 CustomerResolverInterface $customerResolver)",
            constructor,
        )
        .method(
            "__invoke(AddProductReview $addProductReview): ReviewInterface",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productReviewFactory", args[0].clone())?;
    this.set("productReviewRepository", args[1].clone())?;
    this.set("productRepository", args[2].clone())?;
    this.set("customerResolver", args[3].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let add_product_review = &args[0];
    let product = this
        .get("productRepository")?
        .call("findOneByCode", &[&add_product_review.get("productCode")?])?;
    if product.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\ProductNotFoundException",
            &[&Value::from(422)],
        )?);
    }
    let email = add_product_review.get("email")?;
    if email.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Visitor should provide an email")],
        )?);
    }
    let customer = this.get("customerResolver")?.call("resolve", &[&email])?;
    let review = this.get("productReviewFactory")?.call("createNew", &[])?;
    review.call("setTitle", &[&add_product_review.get("title")?])?;
    review.call("setRating", &[&add_product_review.get("rating")?])?;
    review.call("setComment", &[&add_product_review.get("comment")?])?;
    review.call("setReviewSubject", &[&product])?;
    review.call("setAuthor", &[&customer])?;
    product.call("addReview", &[&review])?;
    this.get("productReviewRepository")?
        .call("add", &[&review])?;
    Ok(review)
}
