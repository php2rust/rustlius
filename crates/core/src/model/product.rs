//! `Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Model/Product.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Model\Product";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Component\Product\Model\Product")
        .implements(&[
            r"Sylius\Component\Core\Model\ProductInterface",
            r"Sylius\Component\Core\Model\ReviewableProductInterface",
            r"Sylius\Component\Core\Model\ImagesAwareInterface",
            r"Sylius\Component\Review\Model\ReviewableInterface",
            r"Sylius\Component\Channel\Model\ChannelsAwareInterface",
            r"Sylius\Component\Core\Model\ProductTaxonsAwareInterface",
        ])
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Review\Model\ReviewInterface",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $variantSelectionMethod = 'choice'")
        .property("protected $productTaxons")
        .property("protected $channels")
        .property("protected $mainTaxon")
        .property("protected $reviews")
        .property("protected $averageRating = 0.0")
        .property("protected $images")
        .method("__construct()", constructor)
        .getter(
            "getVariantSelectionMethod(): string",
            "variantSelectionMethod",
        )
        .method(
            "setVariantSelectionMethod(?string $variantSelectionMethod): void",
            set_variant_selection_method,
        )
        .method(
            "isVariantSelectionMethodChoice(): bool",
            is_variant_selection_method_choice,
        )
        .method(
            "getVariantSelectionMethodLabel(): string",
            get_variant_selection_method_label,
        )
        .getter("getProductTaxons(): Collection", "productTaxons")
        .method(
            "addProductTaxon(ProductTaxonInterface $productTaxon): void",
            add_product_taxon,
        )
        .method(
            "removeProductTaxon(ProductTaxonInterface $productTaxon): void",
            remove_product_taxon,
        )
        .contains(
            "hasProductTaxon(ProductTaxonInterface $productTaxon): bool",
            "productTaxons",
        )
        .method("getTaxons(): Collection", get_taxons)
        .method("hasTaxon(TaxonInterface $taxon): bool", has_taxon)
        .method("getChannels(): Collection", get_channels)
        .method(
            r"addChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            add_channel,
        )
        .method(
            r"removeChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): void",
            remove_channel,
        )
        .contains(
            r"hasChannel(\Sylius\Component\Channel\Model\ChannelInterface $channel): bool",
            "channels",
        )
        .method("getShortDescription(): ?string", get_short_description)
        .method(
            "setShortDescription(?string $shortDescription): void",
            set_short_description,
        )
        .getter("getMainTaxon(): ?TaxonInterface", "mainTaxon")
        .setter(
            "setMainTaxon(?TaxonInterface $mainTaxon): void",
            "mainTaxon",
        )
        .getter("getReviews(): Collection", "reviews")
        .method("getAcceptedReviews(): Collection", get_accepted_reviews)
        .method("addReview(ReviewInterface $review): void", add_review)
        .method("removeReview(ReviewInterface $review): void", remove_review)
        .getter("getAverageRating(): ?float", "averageRating")
        .setter(
            "setAverageRating(float $averageRating): void",
            "averageRating",
        )
        .getter("getImages(): Collection", "images")
        .method(
            "getImagesByType(string $type): Collection",
            get_images_by_type,
        )
        .not_empty("hasImages(): bool", "images")
        .contains("hasImage(ImageInterface $image): bool", "images")
        .method("addImage(ImageInterface $image): void", add_image)
        .method("removeImage(ImageInterface $image): void", remove_image)
        .method(
            "static getVariantSelectionMethodLabels(): array",
            get_variant_selection_method_labels,
        )
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): \
                 \\Sylius\\Component\\Product\\Model\\ProductTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call_of(
        r"Sylius\Component\Product\Model\Product",
        "__construct",
        &[],
    )?;
    this.set("productTaxons", collection::empty())?;
    this.set("channels", collection::empty())?;
    this.set("reviews", collection::empty())?;
    this.set("images", collection::empty())?;
    Ok(Value::Null)
}

/// `setVariantSelectionMethod()`.
fn set_variant_selection_method(this: &Value, args: &[Value]) -> Outcome {
    let variant_selection_method = &args[0];
    assert::one_of(&[
        variant_selection_method,
        &Value::from(php_array!["choice", "match"]),
        &php::sprintf(&[
            &Value::from("Wrong variant selection method \"%s\" given."),
            variant_selection_method,
        ])?,
    ])?;
    this.set("variantSelectionMethod", variant_selection_method.clone())?;
    Ok(Value::Null)
}

/// `isVariantSelectionMethodChoice()`.
fn is_variant_selection_method_choice(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &Value::from("choice"),
        &this.get("variantSelectionMethod")?,
    )))
}

/// `getVariantSelectionMethodLabel()`.
fn get_variant_selection_method_label(this: &Value, _: &[Value]) -> Outcome {
    let labels = this.call("getVariantSelectionMethodLabels", &[])?;
    labels.item(&this.get("variantSelectionMethod")?)
}

/// `addProductTaxon()`.
fn add_product_taxon(this: &Value, args: &[Value]) -> Outcome {
    let product_taxon = &args[0];
    if !this.call("hasProductTaxon", &[product_taxon])?.is_truthy() {
        this.get("productTaxons")?.call("add", &[product_taxon])?;
        product_taxon.call("setProduct", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeProductTaxon()`.
fn remove_product_taxon(this: &Value, args: &[Value]) -> Outcome {
    let product_taxon = &args[0];
    if this.call("hasProductTaxon", &[product_taxon])?.is_truthy() {
        this.get("productTaxons")?
            .call("removeElement", &[product_taxon])?;
    }
    Ok(Value::Null)
}

/// `getTaxons()`.
fn get_taxons(this: &Value, _: &[Value]) -> Outcome {
    this.get("productTaxons")?.call(
        "map",
        &[&php::closure(move |args| {
            let product_taxon = &args[0];
            product_taxon.call("getTaxon", &[])
        })],
    )
}

/// `hasTaxon()`.
fn has_taxon(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    this.call("getTaxons", &[])?.call("contains", &[taxon])
}

/// `getChannels()`.
fn get_channels(this: &Value, _: &[Value]) -> Outcome {
    this.get("channels")
}

/// `addChannel()`.
fn add_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::is_instance_of(&[
        channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if !this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("add", &[channel])?;
    }
    Ok(Value::Null)
}

/// `removeChannel()`.
fn remove_channel(this: &Value, args: &[Value]) -> Outcome {
    let channel = &args[0];
    assert::is_instance_of(&[
        channel,
        &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
    ])?;
    if this.call("hasChannel", &[channel])?.is_truthy() {
        this.get("channels")?.call("removeElement", &[channel])?;
    }
    Ok(Value::Null)
}

/// `getShortDescription()`.
fn get_short_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getShortDescription", &[])
}

/// `setShortDescription()`.
fn set_short_description(this: &Value, args: &[Value]) -> Outcome {
    let short_description = &args[0];
    this.call("getTranslation", &[])?
        .call("setShortDescription", &[short_description])?;
    Ok(Value::Null)
}

/// `getAcceptedReviews()`.
fn get_accepted_reviews(this: &Value, _: &[Value]) -> Outcome {
    this.get("reviews")?.call(
        "filter",
        &[&php::closure(move |args| {
            let review = &args[0];
            Ok(Value::from(same(
                &Value::from("accepted"),
                &review.call("getStatus", &[])?,
            )))
        })],
    )
}

/// `addReview()`.
fn add_review(this: &Value, args: &[Value]) -> Outcome {
    let review = &args[0];
    this.get("reviews")?.call("add", &[review])?;
    Ok(Value::Null)
}

/// `removeReview()`.
fn remove_review(this: &Value, args: &[Value]) -> Outcome {
    let review = &args[0];
    this.get("reviews")?.call("removeElement", &[review])?;
    Ok(Value::Null)
}

/// `getImagesByType()`.
fn get_images_by_type(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    this.get("images")?.call(
        "filter",
        &[&{
            let type_ = type_.clone();
            php::closure(move |args| {
                let image = &args[0];
                Ok(Value::from(same(&type_, &image.call("getType", &[])?)))
            })
        }],
    )
}

/// `addImage()`.
fn add_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    image.call("setOwner", &[this])?;
    this.get("images")?.call("add", &[image])?;
    Ok(Value::Null)
}

/// `removeImage()`.
fn remove_image(this: &Value, args: &[Value]) -> Outcome {
    let image = &args[0];
    if this.call("hasImage", &[image])?.is_truthy() {
        image.call("setOwner", &[&Value::Null])?;
        this.get("images")?.call("removeElement", &[image])?;
    }
    Ok(Value::Null)
}

/// `getVariantSelectionMethodLabels()`.
#[expect(clippy::unnecessary_wraps, reason = "the form of a method")]
fn get_variant_selection_method_labels(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["choice" => "sylius.ui.variant_choice", "match" => "sylius.ui.options_matching"],
    ))
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let product_translation = this.call_of(
        r"Sylius\Component\Product\Model\Product",
        "getTranslation",
        &[locale],
    )?;
    assert::is_instance_of(&[
        &product_translation,
        &Value::from(r"Sylius\Component\Core\Model\ProductTranslationInterface"),
    ])?;
    Ok(product_translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Sylius\Component\Core\Model\ProductTranslation", &[])
}
