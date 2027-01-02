//! `ProductImageType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Form/Type/ProductImageType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Form\Type\ProductImageType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private readonly string $productVariantClass")
        .method("__construct(string $productVariantClass)", constructor)
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productVariantClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.has_item(&Value::from("product"))?
        && options
            .item(&Value::from("product"))?
            .is_a(r"Sylius\Component\Core\Model\ProductInterface")
        && !options
            .item(&Value::from("product"))?
            .call("getId", &[])?
            .is_null()
    {
        builder.call("add", &[&Value::from("productVariants"), &Value::from(r"Symfony\Bridge\Doctrine\Form\Type\EntityType"), &Value::from(php_array!["class" => this.get("productVariantClass")?, "label" => "sylius.ui.product_variants", "multiple" => true, "required" => false, "choice_label" => "descriptor", "query_builder" => { let options = options.clone(); php::closure(move |args| { let er = &args[0];
er.call("createQueryBuilder", &[&Value::from("o")])?.call("where", &[&Value::from("o.product = :product")])?.call("setParameter", &[&Value::from("product"), &options.item(&Value::from("product"))?])
 }) }, "autocomplete" => true])])?;
    }
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\Product\ProductImageType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_product_image".into())
}
