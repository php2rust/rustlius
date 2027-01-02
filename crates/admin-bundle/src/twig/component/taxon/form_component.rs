//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Taxon/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Taxon\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Bundle\AdminBundle\Generator\TaxonSlugGeneratorInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
        ])
        .property("protected readonly TaxonSlugGeneratorInterface $slugGenerator")
        .method(
            "__construct(\
                 RepositoryInterface $repository, FormFactoryInterface $formFactory, string \
                 $resourceClass, string $formClass, TaxonSlugGeneratorInterface \
                 $slugGenerator)",
            constructor,
        )
        .method(
            "generateTaxonSlug(string $localeCode): void",
            generate_taxon_slug,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("generateTaxonSlug", "LiveAction", &[])
        .attribute("generateTaxonSlug($localeCode)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugGenerator", args[4].clone())?;
    let repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.call(
        "initialize",
        &[repository, form_factory, resource_class, form_class],
    )?;
    Ok(Value::Null)
}

/// `generateTaxonSlug()`.
fn generate_taxon_slug(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    let name = this
        .get("formValues")?
        .item(&Value::from("translations"))?
        .item(locale_code)?
        .item(&Value::from("name"))?;
    let parent = this.get("repository")?.call(
        "find",
        &[&this.get("formValues")?.item(&Value::from("parent"))?],
    )?;
    this.assign_item(
        "formValues",
        &[
            Some("translations".into()),
            Some(locale_code.clone()),
            Some("slug".into()),
        ],
        this.get("slugGenerator")?
            .call("generate", &[&name, locale_code, &parent])?,
    )?;
    Ok(Value::Null)
}
