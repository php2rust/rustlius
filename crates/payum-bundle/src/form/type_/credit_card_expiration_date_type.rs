//! `CreditCardExpirationDateType`.
//!
//! Upstream: payum/payum-bundle/Form/Type/CreditCardExpirationDateType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Bundle\PayumBundle\Form\Type\CreditCardExpirationDateType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "finishView(FormView $view, FormInterface $form, array $options): void",
            finish_view,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): ?string", get_parent)
        .register();
}

/// `finishView()`.
fn finish_view(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    if same(
        &Value::from("choice"),
        &options.item(&Value::from("widget"))?,
    ) {
        if !view
            .item(&Value::from("day"))?
            .get("vars")?
            .item(&Value::from("value"))?
            .is_truthy()
        {
            view.item(&Value::from("day"))?.assign_item(
                "vars",
                &[Some("value".into())],
                view.item(&Value::from("day"))?
                    .get("vars")?
                    .item(&Value::from("choices"))?
                    .item(&Value::from(0))?
                    .get("value")?,
            )?;
        }
        let mut style = "display:none".into();
        if view
            .item(&Value::from("day"))?
            .get("vars")?
            .item(&Value::from("attr"))?
            .item(&Value::from("style"))?
            .is_truthy()
        {
            style = php::concat(&[
                &view
                    .item(&Value::from("day"))?
                    .get("vars")?
                    .item(&Value::from("attr"))?
                    .item(&Value::from("style"))?,
                &Value::from("; "),
                &style,
            ])?;
        }
        view.item(&Value::from("day"))?.assign_item(
            "vars",
            &[Some("attr".into()), Some("style".into())],
            style.clone(),
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(_: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["max_expiration_year" => ops::add(&php::date(&[&Value::from("Y")])?, &Value::from(10))?, "min_expiration_year" => php::date(&[&Value::from("Y")])?, "years" => php::lazy_option(move |args| { let options = &args[0];
php::range(&[&options.item(&Value::from("min_expiration_year"))?, &options.item(&Value::from("max_expiration_year"))?])
 })])])?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\DateType".into())
}
