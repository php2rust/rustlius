//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Promotion/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Promotion\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Symfony\Component\PropertyAccess\PropertyAccessorInterface"])
        .property("array $deletedRules = []")
        .property("array $deletedActions = []")
        .method(
            "addCollectionItem(\
                 PropertyAccessorInterface $propertyAccessor, string $name, ?string $type = \
                 null): void",
            add_collection_item,
        )
        .method(
            "removeCollectionItem(\
                 PropertyAccessorInterface $propertyAccessor, string $name, int|string $index): \
                 void",
            remove_collection_item,
        )
        .method(
            "private rememberDeletedItem(string $propertyPath, array $item): void",
            remember_deleted_item,
        )
        .method(
            "private recallDeletedItem(string $propertyPath, string $type): ?array",
            recall_deleted_item,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$deletedRules", "LiveProp", &[])
        .attribute("$deletedActions", "LiveProp", &[])
        .attribute("addCollectionItem", "LiveAction", &[])
        .attribute("addCollectionItem($name)", "LiveArg", &[])
        .attribute("addCollectionItem($type)", "LiveArg", &[])
        .attribute("removeCollectionItem", "LiveAction", &[])
        .attribute("removeCollectionItem($name)", "LiveArg", &[])
        .attribute("removeCollectionItem($index)", "LiveArg", &[])
        .register();
}

/// `$propertyAccessor->setValue($this->formValues, ...)`.
fn set_value(this: &Value, accessor: &Value, path: &Value, value: &Value) -> Outcome<()> {
    let values = php::set_at_path(accessor, &[&this.get("formValues")?, path, value])?;
    this.set("formValues", values)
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
        set_value(
            this,
            property_accessor,
            &property_path,
            &PhpArray::new().into(),
        )?;
        data = Value::from(PhpArray::new());
    }
    let index = this.call("provideNewCollectionItemIndex", &[&data])?;
    let item = if type_.is_null() {
        Value::Null
    } else {
        this.call("recallDeletedItem", &[&property_path, type_])?
    };
    set_value(
        this,
        property_accessor,
        &php::sprintf(&[&Value::from("%s[%s]"), &property_path, &index])?,
        &match item.clone() {
            Value::Null => {
                if type_.is_null() {
                    Value::from(PhpArray::new())
                } else {
                    Value::from(php_array!["type" => type_.clone()])
                }
            }
            value => value,
        },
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
    let removed_item = match data.item(index)? {
        Value::Null => Value::Null,
        value => value,
    };
    if php::is_array(&[&removed_item])?.is_truthy()
        && removed_item.has_item(&Value::from("type"))?
        && php::is_string(&[&removed_item.item(&Value::from("type"))?])?.is_truthy()
    {
        this.call("rememberDeletedItem", &[&property_path, &removed_item])?;
    }
    php::unset(&mut data, index)?;
    set_value(this, property_accessor, &property_path, &data)?;
    Ok(Value::Null)
}

/// The property that keeps the items deleted from the list at `path`.
fn deleted_items(path: &Value) -> Option<&'static str> {
    if same(path, &"[rules]".into()) {
        Some("deletedRules")
    } else if same(path, &"[actions]".into()) {
        Some("deletedActions")
    } else {
        None
    }
}

/// `rememberDeletedItem()`.
fn remember_deleted_item(this: &Value, args: &[Value]) -> Outcome {
    if let Some(property) = deleted_items(&args[0]) {
        let item = &args[1];
        let type_ = item.item(&"type".into())?;
        this.assign_item(property, &[Some(type_), None], item.clone())?;
    }
    Ok(Value::Null)
}

/// `recallDeletedItem()`, with `popDeletedItem()`.
fn recall_deleted_item(this: &Value, args: &[Value]) -> Outcome {
    let Some(property) = deleted_items(&args[0]) else {
        return Ok(Value::Null);
    };
    let type_ = &args[1];
    let mut all = this.get(property)?;
    let mut items = all.item(type_)?;
    if !items.is_truthy() {
        return Ok(Value::Null);
    }
    let item = php::array_pop(&mut items, &[])?;
    if items.is_truthy() {
        php::assign(&mut all, &[Some(type_.clone())], items)?;
    } else {
        php::unset(&mut all, type_)?;
    }
    this.set(property, all)?;
    Ok(item)
}
