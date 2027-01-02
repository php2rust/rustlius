//! `SelectAttributeChoicesCollectionType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AttributeBundle/Form/Type/AttributeType/Configuration/SelectAttributeChoicesCollectionType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AttributeBundle\Form\Type\AttributeType\Configuration\SelectAttributeChoicesCollectionType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getParent(): string", get_parent)
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("private getUniqueKey(): string", get_unique_key)
        .method(
            "private resolveValues(array $values): array",
            resolve_values,
        )
        .register();
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    builder.call(
        "addEventListener",
        &[&Value::from("form.submit"), &{
            let this = this.clone();
            php::closure(move |args| {
                let this = &this;
                let event = &args[0];
                let data = event.call("getData", &[])?;
                let form = event.call("getForm", &[])?;
                if !data.is_null() {
                    let mut fixed_data = Value::from(PhpArray::new());
                    for (mut key, values) in data.pairs()? {
                        if !php::is_int(&[&key])?.is_truthy() {
                            php::assign(
                                &mut fixed_data,
                                &[Some(key.clone())],
                                this.call("resolveValues", &[&values])?,
                            )?;
                            continue;
                        }
                        key = php::strval(&key)?;
                        let new_key = this.call("getUniqueKey", &[])?;
                        php::assign(
                            &mut fixed_data,
                            &[Some(new_key.clone())],
                            this.call("resolveValues", &[&values])?,
                        )?;
                        if form.call("offsetExists", &[&key])?.is_truthy() {
                            let type_ = php::class_of(
                                &form
                                    .call("get", &[&key])?
                                    .call("getConfig", &[])?
                                    .call("getType", &[])?
                                    .call("getInnerType", &[])?,
                            );
                            let options = form
                                .call("get", &[&key])?
                                .call("getConfig", &[])?
                                .call("getOptions", &[])?;
                            form.call("remove", &[&key])?;
                            form.call("add", &[&new_key, &type_, &options])?;
                        }
                    }
                    event.call("setData", &[&fixed_data])?;
                }
                Ok(Value::Null)
            })
        }],
    )?;
    Ok(Value::Null)
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Symfony\Component\Form\Extension\Core\Type\CollectionType".into())
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_select_attribute_choices_collection".into())
}

/// `getUniqueKey()`.
fn get_unique_key(_: &Value, _: &[Value]) -> Outcome {
    call_static(r"Ramsey\Uuid\Uuid", "uuid1", &[])?.call("toString", &[])
}

/// `resolveValues()`.
fn resolve_values(_: &Value, args: &[Value]) -> Outcome {
    let values = &args[0];
    let mut fixed_values = Value::from(PhpArray::new());
    for (locale, value) in values.pairs()? {
        if !same(&Value::from(""), &value) && !value.is_null() {
            php::assign(&mut fixed_values, &[Some(locale.clone())], value.clone())?;
        }
    }
    Ok(fixed_values)
}
