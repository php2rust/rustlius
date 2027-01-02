//! `ChannelPriceHistoryConfigType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ChannelPriceHistoryConfigType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ChannelPriceHistoryConfigType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .implements(&[r"Symfony\Component\Form\DataMapperInterface"])
        .import(&[
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
            r"Symfony\Component\Form\DataMapperInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            "Traversable",
        ])
        .property("private readonly TaxonRepositoryInterface $taxonRepository")
        .property("private readonly DataMapperInterface $dataMapper")
        .method(
            "__construct(\
                 TaxonRepositoryInterface $taxonRepository, DataMapperInterface $dataMapper)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method(
            "mapDataToForms(mixed $viewData, Traversable $forms): void",
            map_data_to_forms,
        )
        .method(
            "mapFormsToData(Traversable $forms, mixed $viewData): void",
            map_forms_to_data,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("taxonRepository", args[0].clone())?;
    this.set("dataMapper", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("taxonsExcludedFromShowingLowestPrice"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\TaxonAutocompleteType"), &Value::from(php_array!["label" => "sylius.ui.taxons_for_which_the_lowest_price_is_not_displayed", "required" => false, "multiple" => true, "expanded" => false])])?;
    builder.call("get", &[&Value::from("taxonsExcludedFromShowingLowestPrice")])?.call("addModelTransformer", &[&construct(r"Sylius\Bundle\ResourceBundle\Form\DataTransformer\RecursiveTransformer", &[&construct(r"Symfony\Component\Form\ReversedTransformer", &[&construct(r"Sylius\Bundle\AdminBundle\Form\DataTransformer\ResourceToIdentifierTransformer", &[&this.get("taxonRepository")?, &Value::from("code")])?])?])?])?;
    builder.call("setDataMapper", &[this])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\ChannelPriceHistoryConfigType".into())
}

/// `mapDataToForms()`.
fn map_data_to_forms(this: &Value, args: &[Value]) -> Outcome {
    let view_data = &args[0];
    let forms = &args[1];
    this.get("dataMapper")?
        .call("mapDataToForms", &[view_data, forms])?;
    Ok(Value::Null)
}

/// `mapFormsToData()`, which gives the changed `$viewData` back.
fn map_forms_to_data(this: &Value, args: &[Value]) -> Outcome {
    const EXCLUDED: &str = "taxonsExcludedFromShowingLowestPrice";
    let config = &args[1];
    assert::is_instance_of(&[
        config,
        &Value::from(r"Sylius\Component\Core\Model\ChannelPriceHistoryConfigInterface"),
    ])?;
    let mut forms = php::iterator_to_array(&[&args[0]])?;
    config.call("clearTaxonsExcludedFromShowingLowestPrice", &[])?;
    let excluded = forms.item(&EXCLUDED.into())?.call("getNormData", &[])?;
    if !excluded.is_null() {
        for (_, taxon) in excluded.pairs()? {
            config.call("addTaxonExcludedFromShowingLowestPrice", &[&taxon])?;
        }
    }
    php::unset(&mut forms, &EXCLUDED.into())?;
    let forms = construct(r"Doctrine\Common\Collections\ArrayCollection", &[&forms])?;
    this.get("dataMapper")?
        .call("mapFormsToData", &[&forms, config])
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_channel_price_history_config".into())
}
