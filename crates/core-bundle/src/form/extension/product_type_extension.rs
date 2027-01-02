//! `ProductTypeExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Extension/ProductTypeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Extension\ProductTypeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractTypeExtension")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("static getExtendedTypes(): iterable", get_extended_types)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("channels"), &Value::from(r"Sylius\Bundle\ChannelBundle\Form\Type\ChannelChoiceType"), &Value::from(php_array!["multiple" => true, "expanded" => true, "label" => "sylius.form.product.channels"])])?.call("add", &[&Value::from("mainTaxon"), &Value::from(r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.form.product.main_taxon"])])?.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let product = event.call("getData", &[])?;
let form = event.call("getForm", &[])?;
form.call("add", &[&Value::from("productTaxons"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\Taxon\ProductTaxonAutocompleteChoiceType"), &Value::from(php_array!["label" => "sylius.form.product.taxons", "product" => product.clone(), "multiple" => true])])?;
Ok(Value::Null) })])?.call("add", &[&Value::from("variantSelectionMethod"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => php::array_flip(&[&call_static(r"Sylius\Component\Core\Model\Product", "getVariantSelectionMethodLabels", &[])?])?, "label" => "sylius.form.product.variant_selection_method"])])?.call("add", &[&Value::from("images"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\CoreBundle\Form\Type\Product\ProductImageType", "entry_options" => Value::from(php_array!["product" => options.item(&Value::from("data"))?]), "allow_add" => true, "allow_delete" => true, "by_reference" => false, "label" => "sylius.form.product.images", "block_name" => "entry"])])?;
    Ok(Value::Null)
}

/// `getExtendedTypes()`.
fn get_extended_types(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        r"Sylius\Bundle\ProductBundle\Form\Type\ProductType"
    ]))
}
