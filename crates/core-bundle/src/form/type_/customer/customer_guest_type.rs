//! `CustomerGuestType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/Customer/CustomerGuestType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerGuestType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
        ])
        .property("private RepositoryInterface $customerRepository")
        .property("private FactoryInterface $customerFactory")
        .property("private CanonicalizerInterface $canonicalizer")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups, RepositoryInterface \
                 $customerRepository, FactoryInterface $customerFactory, CanonicalizerInterface \
                 $canonicalizer)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options = []): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("customerRepository", args[2].clone())?;
    this.set("customerFactory", args[3].clone())?;
    this.set("canonicalizer", args[4].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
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
    builder
        .call(
            "add",
            &[
                &Value::from("email"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"),
                &Value::from(php_array!["label" => "sylius.form.customer.email"]),
            ],
        )?
        .call(
            "addEventListener",
            &[&Value::from("form.pre_submit"), &{
                let this = this.clone();
                php::closure(move |args| {
                    let this = &this;
                    let event = &args[0];
                    let data = event.call("getData", &[])?;
                    if !data.has_item(&Value::from("email"))? {
                        return Ok(Value::Null);
                    }
                    let email_canonical = this
                        .get("canonicalizer")?
                        .call("canonicalize", &[&data.item(&Value::from("email"))?])?;
                    let mut customer = this.get("customerRepository")?.call(
                        "findOneBy",
                        &[&Value::from(
                            php_array!["emailCanonical" => email_canonical.clone()],
                        )],
                    )?;
                    let form = event.call("getForm", &[])?;
                    if !customer.is_null() && customer.call("getUser", &[])?.is_null() {
                        form.call("setData", &[&customer])?;
                        return Ok(Value::Null);
                    }
                    customer = this.get("customerFactory")?.call("createNew", &[])?;
                    customer.call("setEmail", &[&data.item(&Value::from("email"))?])?;
                    form.call("setData", &[&customer])?;
                    Ok(Value::Null)
                })
            }],
        )?
        .call("setDataLocked", &[&Value::from(false)])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_customer_guest".into())
}
