//! `TaxonMenuComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Common/TaxonMenuComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Common\TaxonMenuComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
        ])
        .property("protected TaxonRepositoryInterface $taxonRepository")
        .property("protected ChannelContextInterface $channelContext")
        .property("protected LocaleContextInterface $localeContext")
        .method(
            "__construct(\
                 TaxonRepositoryInterface $taxonRepository, ChannelContextInterface \
                 $channelContext, LocaleContextInterface $localeContext)",
            constructor,
        )
        .method("taxons(): array", taxons)
        .attribute("", "AsTwigComponent", &[])
        .attribute("taxons", "ExposeInTemplate", &[("0", "taxons".into())])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonRepository", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    this.set("localeContext", args[2].clone())?;
    Ok(Value::Null)
}

/// `taxons()`.
fn taxons(this: &Value, _: &[Value]) -> Outcome {
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    let menu_taxon = channel.call("getMenuTaxon", &[])?;
    this.get("taxonRepository")?.call(
        "findChildrenByChannelMenuTaxon",
        &[
            &menu_taxon,
            &this.get("localeContext")?.call("getLocaleCode", &[])?,
        ],
    )
}
