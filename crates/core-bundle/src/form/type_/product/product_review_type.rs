//! `ProductReviewType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Product/ProductReviewType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Product\ProductReviewType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ReviewBundle\Form\Type\ReviewType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\ReviewBundle\Form\Type\ReviewType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("addEventListener", &[&Value::from("form.pre_set_data"), &php::closure(move |args| { let event = &args[0];
let form = event.call("getForm", &[])?;
let review = event.call("getData", &[])?;
assert::is_instance_of(&[&review, &Value::from(r"Sylius\Component\Review\Model\ReviewInterface")])?;
if review.call("getAuthor", &[])?.is_null() {
form.call("add", &[&Value::from("author"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerGuestType"), &Value::from(php_array!["constraints" => Value::from(php_array![construct(r"Symfony\Component\Validator\Constraints\Valid", &[])?])])])?;
}
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_product_review".into())
}
