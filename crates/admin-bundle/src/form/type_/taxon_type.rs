//! `TaxonType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/TaxonType.php

use std::collections::HashSet;

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\TaxonType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Taxonomy\Model\TaxonInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let taxon = builder.call("getData", &[])?;
    let mut codes = Vec::new();
    if !taxon.is_null() {
        add_descendant_codes(&taxon, &mut codes, &mut HashSet::new())?;
    }
    builder.call("add", &[&Value::from("images"), &Value::from(r"Symfony\UX\LiveComponent\Form\Type\LiveCollectionType"), &Value::from(php_array!["entry_type" => r"Sylius\Bundle\CoreBundle\Form\Type\Taxon\TaxonImageType", "allow_add" => true, "allow_delete" => true, "by_reference" => false, "button_add_options" => Value::from(php_array!["label" => "sylius.ui.add_image"]), "button_delete_options" => Value::from(php_array!["label" => "sylius.ui.delete"])])])?.call("add", &[&Value::from("parent"), &Value::from(r"Sylius\Bundle\AdminBundle\Form\Type\TaxonAutocompleteType"), &Value::from(php_array!["label" => "sylius.form.taxon.parent", "multiple" => false, "required" => false, "extra_options" => Value::from(php_array!["excluded_taxon_codes" => PhpArray::list(codes)])])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_taxon".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\TaxonomyBundle\Form\Type\TaxonType".into())
}

/// `addDescendantCodes()`: the codes of `taxon` and of all taxons below it.
fn add_descendant_codes(
    taxon: &Value,
    codes: &mut Vec<Value>,
    visited: &mut HashSet<i64>,
) -> Outcome<()> {
    if !visited.insert(php::spl_object_id(&[taxon])?.int()) {
        return Ok(());
    }
    let code = taxon.call("getCode", &[])?;
    if !code.is_null() {
        codes.push(code);
    }
    for (_, child) in taxon.call("getChildren", &[])?.pairs()? {
        add_descendant_codes(&child, codes, visited)?;
    }
    Ok(())
}
