//! `ProductOptionValueChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/Form/Type/ProductOptionValueChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ProductBundle\Form\Type\ProductOptionValueChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).extends(r"Symfony\Component\Form\AbstractType")
.import(&[r"Sylius\Component\Product\Resolver\AvailableProductOptionValuesResolverInterface", r"Symfony\Component\OptionsResolver\OptionsResolver"])
.property("private readonly AvailableProductOptionValuesResolverInterface $availableProductOptionValuesResolver")
.method("__construct(\
                 AvailableProductOptionValuesResolverInterface \
                 $availableProductOptionValuesResolver)", constructor)
.method("configureOptions(OptionsResolver $resolver): void", configure_options)
.method("getParent(): string", get_parent)
.method("getBlockPrefix(): string", get_block_prefix)
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("availableProductOptionValuesResolver", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
let product_option = options.item(&Value::from("option"))?;
if same(&Value::from(true), &options.item(&Value::from("only_available_values"))?) {
if options.item(&Value::from("product"))?.is_null() {
return Err(php::exception("RuntimeException", &[&Value::from("You must specify the \"product\" option when \"only_available_values\" is \
                 true.")])?);
}
return this.get("availableProductOptionValuesResolver")?.call("resolve", &[&options.item(&Value::from("product"))?, &product_option]);
}
product_option.call("getValues", &[])
 }) }, "choice_value" => "code", "choice_label" => "value", "choice_translation_domain" => false, "only_available_values" => false, "product" => Value::Null])])?.call("setRequired", &[&Value::from(php_array!["option"])])?.call("addAllowedTypes", &[&Value::from("option"), &Value::from(php_array![r"Sylius\Component\Product\Model\ProductOptionInterface"])])?.call("addAllowedTypes", &[&Value::from("product"), &Value::from(php_array!["null", r"Sylius\Component\Product\Model\ProductInterface"])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_option_value_choice".into())
}
