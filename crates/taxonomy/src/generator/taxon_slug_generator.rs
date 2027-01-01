//! `TaxonSlugGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Taxonomy/Generator/TaxonSlugGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Taxonomy\Generator\TaxonSlugGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Taxonomy\Generator\TaxonSlugGeneratorInterface"])
        .import(&[
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
            r"Symfony\Component\String\Slugger\SluggerInterface",
        ])
        .property("private ?SluggerInterface $slugger")
        .method(
            "__construct(?SluggerInterface $slugger = null)",
            constructor,
        )
        .method(
            "generate(TaxonInterface $taxon, ?string $locale = null): string",
            generate,
        )
        .method(
            "private transliterate(string $string): string",
            transliterate,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugger", args[0].clone())?;
    if this.get("slugger")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/taxonomy"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Symfony\Component\String\Slugger\SluggerInterface"),
            &Value::from(r"Sylius\Component\Taxonomy\Generator\TaxonSlugGenerator"),
        ])?;
    }
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let taxon = &args[0];
    let locale = &args[1];
    let name = taxon
        .call("getTranslation", &[locale])?
        .call("getName", &[])?;
    assert::not_empty(&[&name, &Value::from("Cannot generate slug without a name.")])?;
    let slug = this.call("transliterate", &[&name])?;
    let parent_taxon = taxon.call("getParent", &[])?;
    if parent_taxon.is_null() {
        return Ok(slug);
    }
    let parent_slug = match parent_taxon
        .call("getTranslation", &[locale])?
        .call("getSlug", &[])?
    {
        value if value.is_truthy() => value,
        _ => this.call("generate", &[&parent_taxon, locale])?,
    };
    php::concat(&[&parent_slug, &Value::from("/"), &slug])
}

/// `transliterate()`.
fn transliterate(this: &Value, args: &[Value]) -> Outcome {
    let string = &args[0];
    if !this.get("slugger")?.is_null() {
        return this
            .get("slugger")?
            .call("slug", &[string])?
            .call("lower", &[])?
            .call("toString", &[]);
    }
    call_static(
        r"Behat\Transliterator\Transliterator",
        "transliterate",
        &[&php::str_replace(&[
            &Value::from("'"),
            &Value::from("-"),
            string,
        ])?],
    )
}
