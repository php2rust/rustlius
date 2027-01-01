//! `Product`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Product/Model/Product.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Product\Model\Product";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one list, as in the PHP class")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Product\Model\ProductInterface",
            "Stringable",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\TimestampableInterface",
            r"Sylius\Resource\Model\SlugAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
            r"Sylius\Component\Attribute\Model\AttributeSubjectInterface",
        ])
        .uses(resource::model::timestampable::timestampable)
        .uses(resource::model::toggleable::toggleable)
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Component\Attribute\Model\AttributeValueInterface",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $attributes")
        .property("protected $variants")
        .property("protected $options")
        .property("protected $associations")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .method("getDescriptor(): string", get_descriptor)
        .method("getSlug(): ?string", get_slug)
        .method("setSlug(?string $slug): void", set_slug)
        .method("getDescription(): ?string", get_description)
        .method(
            "setDescription(?string $description): void",
            set_description,
        )
        .method("getMetaKeywords(): ?string", get_meta_keywords)
        .method(
            "setMetaKeywords(?string $metaKeywords): void",
            set_meta_keywords,
        )
        .method("getMetaDescription(): ?string", get_meta_description)
        .method(
            "setMetaDescription(?string $metaDescription): void",
            set_meta_description,
        )
        .getter("getAttributes(): Collection", "attributes")
        .method(
            "getAttributesByLocale(\
                 string $localeCode, string $fallbackLocaleCode, ?string $baseLocaleCode = \
                 null): Collection",
            get_attributes_by_locale,
        )
        .method(
            "addAttribute(?AttributeValueInterface $attribute): void",
            add_attribute,
        )
        .method(
            "removeAttribute(?AttributeValueInterface $attribute): void",
            remove_attribute,
        )
        .contains(
            "hasAttribute(AttributeValueInterface $attribute): bool",
            "attributes",
        )
        .method(
            "hasAttributeByCodeAndLocale(string $attributeCode, ?string $localeCode = null): bool",
            has_attribute_by_code_and_locale,
        )
        .method(
            "getAttributeByCodeAndLocale(\
                 string $attributeCode, ?string $localeCode = null): ?AttributeValueInterface",
            get_attribute_by_code_and_locale,
        )
        .method("hasVariants(): bool", has_variants)
        .getter("getVariants(): Collection", "variants")
        .method(
            "addVariant(ProductVariantInterface $variant): void",
            add_variant,
        )
        .method(
            "removeVariant(ProductVariantInterface $variant): void",
            remove_variant,
        )
        .contains(
            "hasVariant(ProductVariantInterface $variant): bool",
            "variants",
        )
        .method("getEnabledVariants(): Collection", get_enabled_variants)
        .not_empty("hasOptions(): bool", "options")
        .getter("getOptions(): Collection", "options")
        .method(
            "addOption(ProductOptionInterface $option): void",
            add_option,
        )
        .method(
            "removeOption(ProductOptionInterface $option): void",
            remove_option,
        )
        .contains("hasOption(ProductOptionInterface $option): bool", "options")
        .getter("getAssociations(): Collection", "associations")
        .method(
            "addAssociation(ProductAssociationInterface $association): void",
            add_association,
        )
        .method(
            "removeAssociation(ProductAssociationInterface $association): void",
            remove_association,
        )
        .contains(
            "hasAssociation(ProductAssociationInterface $association): bool",
            "associations",
        )
        .method("isSimple(): bool", is_simple)
        .method("isConfigurable(): bool", is_configurable)
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): ProductTranslationInterface",
            create_translation,
        )
        .method(
            "protected getAttributeInDifferentLocale(\
                 ProductAttributeValueInterface $attributeValue, string $localeCode, ?string \
                 $fallbackLocaleCode = null): AttributeValueInterface",
            get_attribute_in_different_locale,
        )
        .method(
            "protected hasNotEmptyAttributeByCodeAndLocale(\
                 string $attributeCode, string $localeCode): bool",
            has_not_empty_attribute_by_code_and_locale,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("createdAt", construct("DateTime", &[])?)?;
    this.set("attributes", collection::empty())?;
    this.set("associations", collection::empty())?;
    this.set("variants", collection::empty())?;
    this.set("options", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `getName()`.
fn get_name(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getName", &[])
}

/// `setName()`.
fn set_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call("getTranslation", &[])?.call("setName", &[name])?;
    Ok(Value::Null)
}

/// `getDescriptor()`.
fn get_descriptor(this: &Value, _: &[Value]) -> Outcome {
    php::trim(&[&php::sprintf(&[
        &Value::from("%s (%s)"),
        &this.call("getName", &[])?,
        &this.get("code")?,
    ])?])
}

/// `getSlug()`.
fn get_slug(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?.call("getSlug", &[])
}

/// `setSlug()`.
fn set_slug(this: &Value, args: &[Value]) -> Outcome {
    let slug = &args[0];
    this.call("getTranslation", &[])?.call("setSlug", &[slug])?;
    Ok(Value::Null)
}

/// `getDescription()`.
fn get_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getDescription", &[])
}

/// `setDescription()`.
fn set_description(this: &Value, args: &[Value]) -> Outcome {
    let description = &args[0];
    this.call("getTranslation", &[])?
        .call("setDescription", &[description])?;
    Ok(Value::Null)
}

/// `getMetaKeywords()`.
fn get_meta_keywords(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getMetaKeywords", &[])
}

/// `setMetaKeywords()`.
fn set_meta_keywords(this: &Value, args: &[Value]) -> Outcome {
    let meta_keywords = &args[0];
    this.call("getTranslation", &[])?
        .call("setMetaKeywords", &[meta_keywords])?;
    Ok(Value::Null)
}

/// `getMetaDescription()`.
fn get_meta_description(this: &Value, _: &[Value]) -> Outcome {
    this.call("getTranslation", &[])?
        .call("getMetaDescription", &[])
}

/// `setMetaDescription()`.
fn set_meta_description(this: &Value, args: &[Value]) -> Outcome {
    let meta_description = &args[0];
    this.call("getTranslation", &[])?
        .call("setMetaDescription", &[meta_description])?;
    Ok(Value::Null)
}

/// `getAttributesByLocale()`.
fn get_attributes_by_locale(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let mut fallback_locale_code = args[1].clone();
    let mut base_locale_code = args[2].clone();
    if base_locale_code.is_null() || same(&base_locale_code, &fallback_locale_code) {
        base_locale_code = fallback_locale_code.clone();
        fallback_locale_code = Value::Null;
    }
    let attributes = this.get("attributes")?.call(
        "filter",
        &[&{
            let base_locale_code = base_locale_code;
            php::closure(move |args| {
                let attribute = &args[0];
                Ok(Value::from(
                    same(&attribute.call("getLocaleCode", &[])?, &base_locale_code)
                        || attribute.call("getLocaleCode", &[])?.is_null(),
                ))
            })
        }],
    )?;
    let mut attributes_with_fallback = Value::from(PhpArray::new());
    for (_, attribute) in attributes.pairs()? {
        php::assign(
            &mut attributes_with_fallback,
            &[None],
            this.call(
                "getAttributeInDifferentLocale",
                &[&attribute, locale_code, &fallback_locale_code],
            )?,
        )?;
    }
    let collection = collection::from(&attributes_with_fallback)?;
    Ok(collection)
}

/// `addAttribute()`.
fn add_attribute(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    assert::is_instance_of(&[
        attribute,
        &Value::from(r"Sylius\Component\Product\Model\ProductAttributeValueInterface"),
        &Value::from(
            "Attribute objects added to a Product object have to implement \
                 ProductAttributeValueInterface",
        ),
    ])?;
    if !this.call("hasAttribute", &[attribute])?.is_truthy() {
        attribute.call("setProduct", &[this])?;
        this.get("attributes")?.call("add", &[attribute])?;
    }
    Ok(Value::Null)
}

/// `removeAttribute()`.
fn remove_attribute(this: &Value, args: &[Value]) -> Outcome {
    let attribute = &args[0];
    assert::is_instance_of(&[
        attribute,
        &Value::from(r"Sylius\Component\Product\Model\ProductAttributeValueInterface"),
        &Value::from(
            "Attribute objects removed from a Product object have to implement \
                 ProductAttributeValueInterface",
        ),
    ])?;
    if this.call("hasAttribute", &[attribute])?.is_truthy() {
        this.get("attributes")?
            .call("removeElement", &[attribute])?;
        attribute.call("setProduct", &[&Value::Null])?;
    }
    Ok(Value::Null)
}

/// `hasAttributeByCodeAndLocale()`.
fn has_attribute_by_code_and_locale(this: &Value, args: &[Value]) -> Outcome {
    let attribute_code = &args[0];
    let locale_code = &args[1];
    Ok(Value::from(
        !this
            .call(
                "getAttributeByCodeAndLocale",
                &[attribute_code, locale_code],
            )?
            .is_null(),
    ))
}

/// `getAttributeByCodeAndLocale()`.
fn get_attribute_by_code_and_locale(this: &Value, args: &[Value]) -> Outcome {
    let attribute_code = &args[0];
    let mut locale_code = args[1].clone();
    locale_code = match locale_code.clone() {
        value if value.is_truthy() => value,
        _ => this.call("getTranslation", &[])?.call("getLocale", &[])?,
    };
    for (_, attribute) in this.get("attributes")?.pairs()? {
        if same(
            &attribute.call("getAttribute", &[])?.call("getCode", &[])?,
            attribute_code,
        ) && (same(&attribute.call("getLocaleCode", &[])?, &locale_code)
            || attribute.call("getLocaleCode", &[])?.is_null())
        {
            return Ok(attribute);
        }
    }
    Ok(Value::Null)
}

/// `hasVariants()`.
fn has_variants(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        !this
            .call("getVariants", &[])?
            .call("isEmpty", &[])?
            .is_truthy(),
    ))
}

/// `addVariant()`.
fn add_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    if !this.call("hasVariant", &[variant])?.is_truthy() {
        variant.call("setProduct", &[this])?;
        this.get("variants")?.call("add", &[variant])?;
    }
    Ok(Value::Null)
}

/// `removeVariant()`.
fn remove_variant(this: &Value, args: &[Value]) -> Outcome {
    let variant = &args[0];
    if this.call("hasVariant", &[variant])?.is_truthy() {
        variant.call("setProduct", &[&Value::Null])?;
        this.get("variants")?.call("removeElement", &[variant])?;
    }
    Ok(Value::Null)
}

/// `getEnabledVariants()`.
fn get_enabled_variants(this: &Value, _: &[Value]) -> Outcome {
    this.get("variants")?.call(
        "filter",
        &[&php::closure(move |args| {
            let product_variant = &args[0];
            product_variant.call("isEnabled", &[])
        })],
    )
}

/// `addOption()`.
fn add_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    if !this.call("hasOption", &[option])?.is_truthy() {
        this.get("options")?.call("add", &[option])?;
    }
    Ok(Value::Null)
}

/// `removeOption()`.
fn remove_option(this: &Value, args: &[Value]) -> Outcome {
    let option = &args[0];
    if this.call("hasOption", &[option])?.is_truthy() {
        this.get("options")?.call("removeElement", &[option])?;
    }
    Ok(Value::Null)
}

/// `addAssociation()`.
fn add_association(this: &Value, args: &[Value]) -> Outcome {
    let association = &args[0];
    if !this.call("hasAssociation", &[association])?.is_truthy() {
        this.get("associations")?.call("add", &[association])?;
        association.call("setOwner", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeAssociation()`.
fn remove_association(this: &Value, args: &[Value]) -> Outcome {
    let association = &args[0];
    if this.call("hasAssociation", &[association])?.is_truthy() {
        association.call("setOwner", &[&Value::Null])?;
        this.get("associations")?
            .call("removeElement", &[association])?;
    }
    Ok(Value::Null)
}

/// `isSimple()`.
fn is_simple(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        same(&Value::from(1), &this.get("variants")?.call("count", &[])?)
            && !this.call("hasOptions", &[])?.is_truthy(),
    ))
}

/// `isConfigurable()`.
fn is_configurable(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!this.call("isSimple", &[])?.is_truthy()))
}

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let translation = this.call("doGetTranslation", &[locale])?;
    Ok(translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Sylius\Component\Product\Model\ProductTranslation", &[])
}

/// `getAttributeInDifferentLocale()`.
fn get_attribute_in_different_locale(this: &Value, args: &[Value]) -> Outcome {
    let attribute_value = &args[0];
    let locale_code = &args[1];
    let fallback_locale_code = &args[2];
    if !this
        .call(
            "hasNotEmptyAttributeByCodeAndLocale",
            &[&attribute_value.call("getCode", &[])?, locale_code],
        )?
        .is_truthy()
    {
        if !fallback_locale_code.is_null()
            && this
                .call(
                    "hasNotEmptyAttributeByCodeAndLocale",
                    &[&attribute_value.call("getCode", &[])?, fallback_locale_code],
                )?
                .is_truthy()
        {
            return this.call(
                "getAttributeByCodeAndLocale",
                &[&attribute_value.call("getCode", &[])?, fallback_locale_code],
            );
        }
        return Ok(attribute_value.clone());
    }
    this.call(
        "getAttributeByCodeAndLocale",
        &[&attribute_value.call("getCode", &[])?, locale_code],
    )
}

/// `hasNotEmptyAttributeByCodeAndLocale()`.
fn has_not_empty_attribute_by_code_and_locale(this: &Value, args: &[Value]) -> Outcome {
    let attribute_code = &args[0];
    let locale_code = &args[1];
    let attribute_value = this.call(
        "getAttributeByCodeAndLocale",
        &[attribute_code, locale_code],
    )?;
    if attribute_value.is_null() {
        return Ok(Value::from(false));
    }
    let value = attribute_value.call("getValue", &[])?;
    if same(&Value::from(""), &value)
        || value.is_null()
        || same(&Value::from(PhpArray::new()), &value)
    {
        return Ok(Value::from(false));
    }
    Ok(Value::from(true))
}
