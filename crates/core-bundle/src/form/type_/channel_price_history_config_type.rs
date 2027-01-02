//! `ChannelPriceHistoryConfigType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/ChannelPriceHistoryConfigType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\ChannelPriceHistoryConfigType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .implements(&[r"Symfony\Component\Form\DataMapperInterface"])
        .import(&[
            r"Symfony\Component\Form\DataMapperInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            "Traversable",
        ])
        .property("private DataMapperInterface $propertyPathDataMapper")
        .method(
            "__construct(\
                 DataMapperInterface $propertyPathDataMapper, string $dataClass, array \
                 $validationGroups = [])",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "mapDataToForms(mixed $viewData, Traversable $forms): void",
            map_data_to_forms,
        )
        .method(
            "mapFormsToData(Traversable $forms, mixed $viewData)",
            map_forms_to_data,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("propertyPathDataMapper", args[0].clone())?;
    let data_class = &args[1];
    let validation_groups = &args[2];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call("add", &[&Value::from("lowestPriceForDiscountedProductsVisible"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.admin.channel.lowest_price_for_discounted_products_visible", "required" => false])])?.call("add", &[&Value::from("lowestPriceForDiscountedProductsCheckingPeriod"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\IntegerType"), &Value::from(php_array!["label" => "sylius.form.admin.channel.period_for_which_the_lowest_price_is_calculated"])])?.call("add", &[&Value::from("taxonsExcludedFromShowingLowestPrice"), &Value::from(r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.ui.taxons_for_which_the_lowest_price_is_not_displayed", "required" => false, "multiple" => true])])?;
    builder.call("setDataMapper", &[this])?;
    Ok(Value::Null)
}

/// `mapDataToForms()`.
fn map_data_to_forms(this: &Value, args: &[Value]) -> Outcome {
    let view_data = &args[0];
    let forms = &args[1];
    this.get("propertyPathDataMapper")?
        .call("mapDataToForms", &[view_data, forms])?;
    Ok(Value::Null)
}

/// `mapFormsToData()`, which gives the changed `$viewData` back.
fn map_forms_to_data(this: &Value, args: &[Value]) -> Outcome {
    let config = &args[1];
    let interface = r"Sylius\Component\Core\Model\ChannelPriceHistoryConfigInterface";
    assert::is_instance_of(&[config, &interface.into()])?;
    config.call("clearTaxonsExcludedFromShowingLowestPrice", &[])?;
    let taxons = Value::from("taxonsExcludedFromShowingLowestPrice");
    let forms = php::iterator_to_array(&[&args[0]])?;
    for (_, taxon) in forms.item(&taxons)?.call("getData", &[])?.pairs()? {
        config.call("addTaxonExcludedFromShowingLowestPrice", &[&taxon])?;
    }
    let others: PhpArray = forms
        .as_array()
        .into_iter()
        .flatten()
        .filter(|(name, _)| name.to_value() != taxons)
        .map(|(name, form)| (name.clone(), form.clone()))
        .collect();
    let others = collection::of(others);
    this.get("propertyPathDataMapper")?
        .call("mapFormsToData", &[&others, config])
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_channel_price_history_config".into())
}
