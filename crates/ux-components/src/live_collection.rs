//! `LiveCollectionTrait`.
//!
//! Upstream: symfony/ux-live-component/src/LiveCollectionTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn live_collection(class: Class) -> Class {
    class
        .uses(crate::component_with_form::component_with_form)
        .property("array $liveCollectionRemovedKeys = []")
        .method(
            "addCollectionItem(\
                 \\Symfony\\Component\\PropertyAccess\\PropertyAccessorInterface \
                 $propertyAccessor, string $name): void",
            add_collection_item,
        )
        .method(
            "removeCollectionItem(\
                 \\Symfony\\Component\\PropertyAccess\\PropertyAccessorInterface \
                 $propertyAccessor, string $name, int $index): void",
            remove_collection_item,
        )
        .method(
            "private fieldNameToPropertyPath(\
                 string $collectionFieldName, string $rootFormName): string",
            field_name_to_property_path,
        )
        .attribute("$liveCollectionRemovedKeys", "LiveProp", &[])
        .attribute("addCollectionItem", "LiveAction", &[])
        .attribute("addCollectionItem($name)", "LiveArg", &[])
        .attribute("removeCollectionItem", "LiveAction", &[])
        .attribute("removeCollectionItem($name)", "LiveArg", &[])
        .attribute("removeCollectionItem($index)", "LiveArg", &[])
}

/// `addCollectionItem()`.
fn add_collection_item(this: &Value, args: &[Value]) -> Outcome {
    let property_accessor = &args[0];
    let name = &args[1];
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
    let used_keys = php::array_merge(&[
        &php::array_keys(&[&data])?,
        &match this.get("liveCollectionRemovedKeys")?.item(name)? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    ])?;
    let index = if same(&Value::from(PhpArray::new()), &used_keys) {
        Value::from(0)
    } else {
        ops::add(&php::max(&[&used_keys])?, &Value::from(1))?
    };
    this.set(
        "formValues",
        php::set_at_path(
            property_accessor,
            &[
                &this.get("formValues")?,
                &php::concat(&[
                    &property_path,
                    &php::concat(&[&Value::from("["), &index, &Value::from("]")])?,
                ])?,
                &Value::from(PhpArray::new()),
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
    this.assign_item(
        "liveCollectionRemovedKeys",
        &[Some(name.clone()), None],
        index.clone(),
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
