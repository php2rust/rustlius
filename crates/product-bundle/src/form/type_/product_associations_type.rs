//! `ProductAssociationsType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductAssociationsType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductAssociationsType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private readonly RepositoryInterface $productAssociationTypeRepository")
        .property(
            "private readonly DataTransformerInterface $productsToProductAssociationsTransformer",
        )
        .method(
            "__construct(\
                 RepositoryInterface $productAssociationTypeRepository, \
                 DataTransformerInterface $productsToProductAssociationsTransformer)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productAssociationTypeRepository", args[0].clone())?;
    this.set("productsToProductAssociationsTransformer", args[1].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder.call(
        "addModelTransformer",
        &[&this.get("productsToProductAssociationsTransformer")?],
    )?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["entries" => this.get("productAssociationTypeRepository")?.call("findAll", &[])?, "entry_type" => r"Symfony\Component\Form\Extension\Core\Type\TextType", "entry_name" => php::closure(move |args| { let product_association_type = &args[0];
product_association_type.call("getCode", &[])
 }), "entry_options" => php::closure(move |args| { let product_association_type = &args[0];
Ok(Value::from(php_array!["label" => product_association_type.call("getName", &[])?]))
 })])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\ResourceBundle\Form\Type\FixedCollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_associations".into())
}
