//! `AssociationComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/AssociationComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\AssociationComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
.import(&[r"Doctrine\Common\Collections\Collection", r"Sylius\Component\Channel\Context\ChannelContextInterface", r"Sylius\Component\Core\Repository\ProductAssociationRepositoryInterface", r"Sylius\Component\Product\Model\ProductAssociationInterface"])
.property("ProductAssociationInterface $productAssociation")
.property("protected readonly ProductAssociationRepositoryInterface $productAssociationRepository")
.property("protected readonly ChannelContextInterface $channelContext")
.method("__construct(\
                 ProductAssociationRepositoryInterface $productAssociationRepository, \
                 ChannelContextInterface $channelContext)", constructor)
.method("associatedProducts(): Collection", associated_products)
.attribute("", "AsTwigComponent", &[])
.attribute("$productAssociation", "ExposeInTemplate", &[("0", "product_association".into())])
.attribute("associatedProducts", "ExposeInTemplate", &[("0", "associated_products".into())])
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productAssociationRepository", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `associatedProducts()`.
fn associated_products(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    let product_association = this.get("productAssociationRepository")?.call(
        "findWithProductsWithinChannel",
        &[
            &this.get("productAssociation")?.call("getId", &[])?,
            &channel,
        ],
    )?;
    product_association.call("getAssociatedProducts", &[])
}
