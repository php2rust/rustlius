//! `ProductAssociationRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/ProductAssociationRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\ProductAssociationRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ProductBundle\Doctrine\ORM\ProductAssociationRepository")
        .implements(&[r"Sylius\Component\Core\Repository\ProductAssociationRepositoryInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\ChannelInterface",
            r"Sylius\Component\Product\Model\ProductAssociationInterface",
        ])
        .method(
            "findWithProductsWithinChannel(\
                 int $associationId, ChannelInterface $channel): ProductAssociationInterface",
            find_with_products_within_channel,
        )
        .register();
}

/// `findWithProductsWithinChannel()`.
fn find_with_products_within_channel(this: &Value, args: &[Value]) -> Outcome {
    let association_id = &args[0];
    let channel = &args[1];
    let mut product_association = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("addSelect", &[&Value::from("associatedProduct")])?
        .call(
            "leftJoin",
            &[
                &Value::from("o.associatedProducts"),
                &Value::from("associatedProduct"),
                &Value::from("WITH"),
                &Value::from("associatedProduct.enabled = true"),
            ],
        )?
        .call(
            "innerJoin",
            &[
                &Value::from("associatedProduct.channels"),
                &Value::from("channel"),
                &Value::from("WITH"),
                &Value::from("channel = :channel"),
            ],
        )?
        .call("andWhere", &[&Value::from("o.id = :associationId")])?
        .call(
            "setParameter",
            &[&Value::from("associationId"), association_id],
        )?
        .call("setParameter", &[&Value::from("channel"), channel])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])?;
    if product_association.is_null() {
        product_association = this.call("find", &[association_id])?;
        product_association.call("clearAssociatedProducts", &[])?;
    }
    Ok(product_association)
}
