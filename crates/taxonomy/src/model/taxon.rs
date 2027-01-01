//! `Taxon`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Model/Taxon.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxonomy\Model\Taxon";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
            "Stringable",
            r"Sylius\Resource\Model\ToggleableInterface",
            r"Sylius\Resource\Model\SlugAwareInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Model\TranslatableInterface",
            r"Sylius\Resource\Model\CodeAwareInterface",
        ])
        .uses(resource::model::translatable::translatable)
        .alias("__construct", "private initializeTranslationsCollection")
        .alias("getTranslation", "private doGetTranslation")
        .uses(resource::model::toggleable::toggleable)
        .import(&[
            r"Doctrine\Common\Collections\Collection",
            r"Sylius\Resource\Model\TranslationInterface",
        ])
        .property("protected $id")
        .property("protected $code")
        .property("protected $root")
        .property("protected $parent")
        .property("protected $children")
        .property("protected $left")
        .property("protected $right")
        .property("protected $level")
        .property("protected $position")
        .method("__construct()", constructor)
        .method("__toString(): string", to_string)
        .getter("getId()", "id")
        .getter("getCode(): ?string", "code")
        .setter("setCode(?string $code): void", "code")
        .method("isRoot(): bool", is_root)
        .getter("getRoot(): ?TaxonInterface", "root")
        .getter("getParent(): ?TaxonInterface", "parent")
        .method("setParent(?TaxonInterface $taxon): void", set_parent)
        .method("getAncestors(): Collection", get_ancestors)
        .getter("getChildren(): Collection", "children")
        .contains("hasChild(TaxonInterface $taxon): bool", "children")
        .not_empty("hasChildren(): bool", "children")
        .method("addChild(TaxonInterface $taxon): void", add_child)
        .method("removeChild(TaxonInterface $taxon): void", remove_child)
        .method("getEnabledChildren(): Collection", get_enabled_children)
        .method("getName(): ?string", get_name)
        .method("setName(?string $name): void", set_name)
        .method(
            "getFullname(string $pathDelimiter = ' / '): ?string",
            get_fullname,
        )
        .method("getSlug(): ?string", get_slug)
        .method("setSlug(?string $slug): void", set_slug)
        .method("getDescription(): ?string", get_description)
        .method(
            "setDescription(?string $description): void",
            set_description,
        )
        .getter("getLeft(): ?int", "left")
        .setter("setLeft(?int $left): void", "left")
        .getter("getRight(): ?int", "right")
        .setter("setRight(?int $right): void", "right")
        .getter("getLevel(): ?int", "level")
        .setter("setLevel(?int $level): void", "level")
        .getter("getPosition(): ?int", "position")
        .setter("setPosition(?int $position): void", "position")
        .method(
            "getTranslation(?string $locale = null): TranslationInterface",
            get_translation,
        )
        .method(
            "protected createTranslation(): TaxonTranslationInterface",
            create_translation,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.call("initializeTranslationsCollection", &[])?;
    this.set("children", collection::empty())?;
    Ok(Value::Null)
}

/// `__toString()`.
fn to_string(this: &Value, _: &[Value]) -> Outcome {
    php::strval(&this.call("getName", &[])?)
}

/// `isRoot()`.
fn is_root(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(this.get("parent")?.is_null()))
}

/// `setParent()`.
fn set_parent(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    this.set("parent", taxon.clone())?;
    if !taxon.is_null() {
        taxon.call("addChild", &[this])?;
    }
    Ok(Value::Null)
}

/// `getAncestors()`.
fn get_ancestors(this: &Value, _: &[Value]) -> Outcome {
    let mut ancestors = Value::from(PhpArray::new());
    {
        let mut ancestor = this.call("getParent", &[])?;
        while !ancestor.is_null() {
            php::assign(&mut ancestors, &[None], ancestor.clone())?;
            ancestor = ancestor.call("getParent", &[])?;
        }
    }
    let collection = collection::from(&ancestors)?;
    Ok(collection)
}

/// `addChild()`.
fn add_child(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    if !this.call("hasChild", &[taxon])?.is_truthy() {
        this.get("children")?.call("add", &[taxon])?;
    }
    if !same(this, &taxon.call("getParent", &[])?) {
        taxon.call("setParent", &[this])?;
    }
    Ok(Value::Null)
}

/// `removeChild()`.
fn remove_child(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    if this.call("hasChild", &[taxon])?.is_truthy() {
        taxon.call("setParent", &[&Value::Null])?;
        this.get("children")?.call("removeElement", &[taxon])?;
    }
    Ok(Value::Null)
}

/// `getEnabledChildren()`.
fn get_enabled_children(this: &Value, _: &[Value]) -> Outcome {
    this.get("children")?.call(
        "filter",
        &[&php::closure(move |args| {
            let child_taxon = &args[0];
            child_taxon.call("isEnabled", &[])
        })],
    )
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

/// `getFullname()`.
fn get_fullname(this: &Value, args: &[Value]) -> Outcome {
    let path_delimiter = &args[0];
    if this.call("isRoot", &[])?.is_truthy() {
        return this.call("getName", &[]);
    }
    php::sprintf(&[
        &Value::from("%s%s%s"),
        &this
            .call("getParent", &[])?
            .call("getFullname", &[path_delimiter])?,
        path_delimiter,
        &this.call("getName", &[])?,
    ])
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

/// `getTranslation()`.
fn get_translation(this: &Value, args: &[Value]) -> Outcome {
    let locale = &args[0];
    let translation = this.call("doGetTranslation", &[locale])?;
    Ok(translation)
}

/// `createTranslation()`.
fn create_translation(_: &Value, _: &[Value]) -> Outcome {
    construct(r"Sylius\Component\Taxonomy\Model\TaxonTranslation", &[])
}
