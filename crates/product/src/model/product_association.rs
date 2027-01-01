//! `ProductAssociation`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/ProductAssociation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\ProductAssociation";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Model\ProductAssociationInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .import(&[r"Doctrine\Common\Collections\Collection"])
        .property("protected $id")
        .property("protected $type")
        .property("protected $owner")
        .property("protected $associatedProducts")
        .method("__construct()", constructor)
        .getter("getId()", "id")
        .getter("getType(): ?ProductAssociationTypeInterface", "type")
        .setter(
            "setType(?ProductAssociationTypeInterface $type): void",
            "type",
        )
        .getter("getOwner(): ?ProductInterface", "owner")
        .setter("setOwner(?ProductInterface $owner): void", "owner")
        .getter("getAssociatedProducts(): Collection", "associatedProducts")
        .contains(
            "hasAssociatedProduct(ProductInterface $product): bool",
            "associatedProducts",
        )
        .method(
            "addAssociatedProduct(ProductInterface $product): void",
            add_associated_product,
        )
        .method(
            "removeAssociatedProduct(ProductInterface $product): void",
            remove_associated_product,
        )
        .method("clearAssociatedProducts(): void", clear_associated_products)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("updatedAt", construct("DateTime", &[])?)?;
    this.set("associatedProducts", collection::empty())?;
    Ok(Value::Null)
}

/// `addAssociatedProduct()`.
fn add_associated_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    if !this.call("hasAssociatedProduct", &[product])?.is_truthy() {
        this.get("associatedProducts")?.call("add", &[product])?;
    }
    Ok(Value::Null)
}

/// `removeAssociatedProduct()`.
fn remove_associated_product(this: &Value, args: &[Value]) -> Outcome {
    let product = &args[0];
    if this.call("hasAssociatedProduct", &[product])?.is_truthy() {
        this.get("associatedProducts")?
            .call("removeElement", &[product])?;
    }
    Ok(Value::Null)
}

/// `clearAssociatedProducts()`.
fn clear_associated_products(this: &Value, _: &[Value]) -> Outcome {
    this.get("associatedProducts")?.call("clear", &[])?;
    Ok(Value::Null)
}
