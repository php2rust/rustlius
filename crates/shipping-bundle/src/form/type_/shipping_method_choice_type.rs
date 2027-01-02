//! `ShippingMethodChoiceType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShippingBundle/Form/Type/ShippingMethodChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShippingBundle\Form\Type\ShippingMethodChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Sylius\Component\Shipping\Resolver\ShippingMethodsResolverInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\FormView",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private ShippingMethodsResolverInterface $shippingMethodsResolver")
        .property("private ServiceRegistryInterface $calculators")
        .property("private RepositoryInterface $repository")
        .method(
            "__construct(\
                 ShippingMethodsResolverInterface $shippingMethodsResolver, \
                 ServiceRegistryInterface $calculators, RepositoryInterface $repository)",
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
        .method(
            "buildView(FormView $view, FormInterface $form, array $options): void",
            build_view,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shippingMethodsResolver", args[0].clone())?;
    this.set("calculators", args[1].clone())?;
    this.set("repository", args[2].clone())?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    if options.item(&Value::from("multiple"))?.is_truthy() {
        builder.call(
            "addModelTransformer",
            &[&construct(
                r"Symfony\Bridge\Doctrine\Form\DataTransformer\CollectionToArrayTransformer",
                &[],
            )?],
        )?;
    }
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["choices" => { let this = this.clone(); php::lazy_option(move |args| { let this = &this; let options = &args[0];
if options.has_item(&Value::from("subject"))? && this.get("shippingMethodsResolver")?.call("supports", &[&options.item(&Value::from("subject"))?])?.is_truthy() {
return this.get("shippingMethodsResolver")?.call("getSupportedMethods", &[&options.item(&Value::from("subject"))?]);
}
this.get("repository")?.call("findAll", &[])
 }) }, "choice_value" => "code", "choice_label" => "name", "choice_translation_domain" => false])])?.call("setDefined", &[&Value::from(php_array!["subject"])])?.call("setAllowedTypes", &[&Value::from("subject"), &Value::from(r"Sylius\Component\Shipping\Model\ShippingSubjectInterface")])?;
    Ok(Value::Null)
}

/// `buildView()`.
fn build_view(this: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    let options = &args[2];
    if !options.has_item(&Value::from("subject"))? {
        return Ok(Value::Null);
    }
    let subject = options.item(&Value::from("subject"))?;
    let mut shipping_costs = Value::from(PhpArray::new());
    for (_, choice_view) in view.get("vars")?.item(&Value::from("choices"))?.pairs()? {
        let method = choice_view.get("data")?;
        if !method.is_a(r"Sylius\Component\Shipping\Model\ShippingMethodInterface") {
            return Err(php::exception(
                r"Symfony\Component\Form\Exception\UnexpectedTypeException",
                &[
                    &method,
                    &Value::from(r"Sylius\Component\Shipping\Model\ShippingMethodInterface"),
                ],
            )?);
        }
        let calculator = this
            .get("calculators")?
            .call("get", &[&method.call("getCalculator", &[])?])?;
        php::assign(
            &mut shipping_costs,
            &[Some(choice_view.get("value")?)],
            calculator.call(
                "calculate",
                &[&subject, &method.call("getConfiguration", &[])?],
            )?,
        )?;
    }
    view.assign_item(
        "vars",
        &[Some("shipping_costs".into())],
        shipping_costs.clone(),
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shipping_method_choice".into())
}
