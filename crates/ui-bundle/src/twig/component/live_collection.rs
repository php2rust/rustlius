//! `LiveCollectionTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component/LiveCollectionTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn live_collection(class: Class) -> Class {
    class
        .uses(ux_components::component_with_form::component_with_form)
        .method(
            "addCollectionItem(\
                 \\Symfony\\Component\\PropertyAccess\\PropertyAccessorInterface \
                 $propertyAccessor, string $name, ?string $type = null): void",
            add_collection_item,
        )
        .method(
            "removeCollectionItem(\
                 \\Symfony\\Component\\PropertyAccess\\PropertyAccessorInterface \
                 $propertyAccessor, string $name, int|string $index): void",
            remove_collection_item,
        )
        .method(
            "protected fieldNameToPropertyPath(\
                 string $collectionFieldName, string $rootFormName): string",
            field_name_to_property_path,
        )
        .method(
            "protected provideNewCollectionItemIndex(array $data): int",
            provide_new_collection_item_index,
        )
        .attribute("addCollectionItem", "LiveAction", &[])
        .attribute("addCollectionItem($name)", "LiveArg", &[])
        .attribute("addCollectionItem($type)", "LiveArg", &[])
        .attribute("removeCollectionItem", "LiveAction", &[])
        .attribute("removeCollectionItem($name)", "LiveArg", &[])
        .attribute("removeCollectionItem($index)", "LiveArg", &[])
}

/// `addCollectionItem()`.
fn add_collection_item(this: &Value, args: &[Value]) -> Outcome {
    let property_accessor = &args[0];
    let name = &args[1];
    let type_ = &args[2];
    let property_path = this.call("fieldNameToPropertyPath", &[name, &this.get("formName")?])?;
    let mut data =
        property_accessor.call("getValue", &[&this.get("formValues")?, &property_path])?;
    if !php::is_array(&[&data])?.is_truthy() {
        this.set(
            "formValues",
            php::set_at_path(
                property_accessor,
                &[
                    &this.get("formValues")?,
                    &property_path,
                    &Value::from(PhpArray::new()),
                ],
            )?,
        )?;
        data = Value::from(PhpArray::new());
    }
    let index = this.call("provideNewCollectionItemIndex", &[&data])?;
    this.set(
        "formValues",
        php::set_at_path(
            property_accessor,
            &[
                &this.get("formValues")?,
                &php::sprintf(&[&Value::from("%s[%s]"), &property_path, &index])?,
                &if type_.is_null() {
                    Value::from(PhpArray::new())
                } else {
                    Value::from(php_array!["type" => type_.clone()])
                },
            ],
        )?,
    )?;
    Ok(Value::Null)
}

/// `removeCollectionItem()`.
fn remove_collection_item(this: &Value, args: &[Value]) -> Outcome {
    let property_accessor = &args[0];
    let name = &args[1];
    let index = &args[2];
    let property_path = this.call("fieldNameToPropertyPath", &[name, &this.get("formName")?])?;
    let mut data =
        property_accessor.call("getValue", &[&this.get("formValues")?, &property_path])?;
    php::unset(&mut data, index)?;
    this.set(
        "formValues",
        php::set_at_path(
            property_accessor,
            &[&this.get("formValues")?, &property_path, &data],
        )?,
    )?;
    Ok(Value::Null)
}

/// `fieldNameToPropertyPath()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn field_name_to_property_path(_: &Value, args: &[Value]) -> Outcome {
    let collection_field_name = &args[0];
    let root_form_name = &args[1];
    let mut property_path = collection_field_name.clone();
    if php::str_starts_with(&[collection_field_name, root_form_name])?.is_truthy() {
        property_path = php::substr_replace(&[
            collection_field_name,
            &Value::from(""),
            &Value::from(0),
            &php::mb_strlen(&[root_form_name])?,
        ])?;
    }
    if !php::str_starts_with(&[&property_path, &Value::from("[")])?.is_truthy() {
        property_path = php::concat(&[&Value::from("["), &property_path, &Value::from("]")])?;
    }
    Ok(property_path)
}

/// `provideNewCollectionItemIndex()`.
fn provide_new_collection_item_index(_: &Value, args: &[Value]) -> Outcome {
    let data = &args[0];
    if same(&Value::from(PhpArray::new()), data) {
        return Ok(Value::from(0));
    }
    let keys = php::array_keys(&[data])?;
    let numeric_keys = php::array_filter(&[&keys, &Value::from("is_numeric")])?;
    if same(&Value::from(PhpArray::new()), &numeric_keys) {
        return Ok(Value::from(0));
    }
    if same(&php::count(&[&keys])?, &php::count(&[&numeric_keys])?) {
        return ops::add(&php::max(&[&keys])?, &Value::from(1));
    }
    ops::add(&php::max(&[&numeric_keys])?, &Value::from(1))
}
