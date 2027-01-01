//! `SummaryComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/SummaryComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\SummaryComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).uses(ux_components::default_action::default_action).uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component).uses(crate::twig::component::product::trait_::product_live_prop::product_live_prop).uses(crate::twig::component::product::trait_::product_variant_live_prop::product_variant_live_prop).uses(ui_bundle::twig::component::template_prop::template_prop)
.import(&[r"Sylius\Component\Core\Repository\ProductRepositoryInterface", r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface", r"Sylius\Component\Product\Resolver\ProductVariantResolverInterface"])
.property("protected readonly ProductVariantResolverInterface $productVariantResolver")
.method("__construct(\
                 ProductVariantResolverInterface $productVariantResolver, \
                 ProductRepositoryInterface $productRepository, \
                 ProductVariantRepositoryInterface $productVariantRepository)", constructor)
.method("postMount(): void", post_mount)
.method("updateProductVariant(mixed $variantId): void", update_product_variant)
.attribute("", "AsLiveComponent", &[])
.attribute("postMount", "PostMount", &[])
.attribute("updateProductVariant", "LiveListener", &[("0", "sylius:shop:variant_changed".into())])
.attribute("updateProductVariant($variantId)", "LiveArg", &[])
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantResolver", args[0].clone())?;
    let product_repository = &args[1];
    let product_variant_repository = &args[2];
    this.call("initializeProduct", &[product_repository])?;
    this.call("initializeProductVariant", &[product_variant_repository])?;
    Ok(Value::Null)
}

/// `postMount()`.
fn post_mount(this: &Value, _: &[Value]) -> Outcome {
    let variant = this
        .get("productVariantResolver")?
        .call("getVariant", &[&this.get("product")?])?;
    this.set("variant", variant.clone())?;
    Ok(Value::Null)
}

/// `updateProductVariant()`.
fn update_product_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant_id = &args[0];
    if variant_id.is_null() {
        return Ok(Value::Null);
    }
    let changed_variant = this
        .get("productVariantRepository")?
        .call("find", &[variant_id])?;
    if same(&changed_variant, &this.get("variant")?) {
        return Ok(Value::Null);
    }
    this.set(
        "variant",
        if changed_variant.call("isEnabled", &[])?.is_truthy() {
            changed_variant.clone()
        } else {
            Value::Null
        },
    )?;
    Ok(Value::Null)
}
