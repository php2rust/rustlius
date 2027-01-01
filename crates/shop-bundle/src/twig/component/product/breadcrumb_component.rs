//! `BreadcrumbComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/BreadcrumbComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\BreadcrumbComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Core\Model\TaxonInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
            r"Symfony\Component\HttpFoundation\RequestStack",
        ])
        .property("protected RequestStack $requestStack")
        .property("protected TaxonRepositoryInterface $taxonRepository")
        .property("protected LocaleContextInterface $localeContext")
        .method(
            "__construct(\
                 RequestStack $requestStack, TaxonRepositoryInterface $taxonRepository, \
                 LocaleContextInterface $localeContext)",
            constructor,
        )
        .method("taxon(): TaxonInterface", taxon)
        .attribute("", "AsTwigComponent", &[])
        .attribute("taxon", "ExposeInTemplate", &[("0", "taxon".into())])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("requestStack", args[0].clone())?;
    this.set("taxonRepository", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `taxon()`.
fn taxon(this: &Value, _: &[Value]) -> Outcome {
    let request = this.get("requestStack")?.call("getCurrentRequest", &[])?;
    let taxon_slug = request
        .get("attributes")?
        .call("get", &[&Value::from("slug")])?;
    if taxon_slug.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Taxon slug is required to render breadcrumb.")],
        )?);
    }
    let taxon = this.get("taxonRepository")?.call(
        "findOneBySlug",
        &[
            &taxon_slug,
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
        ],
    )?;
    Ok(taxon)
}
