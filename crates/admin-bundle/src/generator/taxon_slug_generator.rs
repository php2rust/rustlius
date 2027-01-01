//! `TaxonSlugGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Generator/TaxonSlugGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Generator\TaxonSlugGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).implements(&[r"Sylius\Bundle\AdminBundle\Generator\TaxonSlugGeneratorInterface"])
.import(&[r"Sylius\Component\Core\Model\TaxonInterface", r"Symfony\Component\String\Slugger\SluggerInterface"])
.property(r"private \Sylius\Component\Taxonomy\Generator\TaxonSlugGeneratorInterface $slugGenerator")
.property("private ?SluggerInterface $slugger")
.method("__construct(\
                 \\Sylius\\Component\\Taxonomy\\Generator\\TaxonSlugGeneratorInterface \
                 $slugGenerator, ?SluggerInterface $slugger = null)", constructor)
.method("generate(string $name, string $localeCode, ?TaxonInterface $parent = null): string", generate)
.method("private transliterate(string $string): string", transliterate)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugGenerator", args[0].clone())?;
    this.set("slugger", args[1].clone())?;
    if this.get("slugger")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/admin-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Symfony\Component\String\Slugger\SluggerInterface"),
            &Value::from(r"Sylius\Bundle\AdminBundle\Generator\TaxonSlugGenerator"),
        ])?;
    }
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let locale_code = &args[1];
    let parent = &args[2];
    let slug = this.call("transliterate", &[name])?;
    if parent.is_null() {
        return Ok(slug);
    }
    let parent_slug = this
        .get("slugGenerator")?
        .call("generate", &[parent, locale_code])?;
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
