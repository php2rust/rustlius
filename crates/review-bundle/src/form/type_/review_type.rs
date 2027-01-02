//! `ReviewType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ReviewBundle/Form/Type/ReviewType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ReviewBundle\Form\Type\ReviewType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method(
            "private createRatingList(int $maxRate): array",
            create_rating_list,
        )
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call("add", &[&Value::from("rating"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType"), &Value::from(php_array!["choices" => this.call("createRatingList", &[&options.item(&Value::from("rating_steps"))?])?, "label" => "sylius.form.review.rating", "expanded" => true, "multiple" => false])])?.call("add", &[&Value::from("title"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["label" => "sylius.form.review.title"])])?.call("add", &[&Value::from("comment"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextareaType"), &Value::from(php_array!["label" => "sylius.form.review.comment"])])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    this.call_of(
        r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType",
        "configureOptions",
        &[resolver],
    )?;
    resolver.call(
        "setDefaults",
        &[&Value::from(php_array!["rating_steps" => 5])],
    )?;
    Ok(Value::Null)
}

/// `createRatingList()`.
fn create_rating_list(_: &Value, args: &[Value]) -> Outcome {
    let max_rate = &args[0];
    let mut ratings = Value::from(PhpArray::new());
    {
        let mut i = Value::from(1);
        while !ops::less(max_rate, &i) {
            php::assign(&mut ratings, &[Some(i.clone())], i.clone())?;
            i = ops::add(&i, &Value::from(1))?;
        }
    }
    Ok(ratings)
}
