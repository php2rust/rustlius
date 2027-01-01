//! `SelectProductAttributeChoiceRemoveListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ProductBundle/EventListener/SelectProductAttributeChoiceRemoveListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ProductBundle\EventListener\SelectProductAttributeChoiceRemoveListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\Event\LifecycleEventArgs",
            r"Doctrine\Persistence\ObjectManager",
        ])
        .property("private string $productAttributeValueClass")
        .method(
            "__construct(string $productAttributeValueClass)",
            constructor,
        )
        .method("postUpdate(LifecycleEventArgs $event): void", post_update)
        .method(
            "removeValues(ObjectManager $entityManager, array $choiceKeys): void",
            remove_values,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("productAttributeValueClass", args[0].clone())?;
    Ok(Value::Null)
}

/// `postUpdate()`.
fn post_update(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let product_attribute = event.call("getObject", &[])?;
    if !product_attribute.is_a(r"Sylius\Component\Product\Model\ProductAttributeInterface") {
        return Ok(Value::Null);
    }
    if !same(
        &product_attribute.call("getType", &[])?,
        &Value::from("select"),
    ) {
        return Ok(Value::Null);
    }
    let entity_manager = event.call("getObjectManager", &[])?;
    assert::is_instance_of(&[
        &entity_manager,
        &Value::from(r"Doctrine\ORM\EntityManagerInterface"),
    ])?;
    let unit_of_work = entity_manager.call("getUnitOfWork", &[])?;
    let change_set = unit_of_work.call("getEntityChangeSet", &[&product_attribute])?;
    let old_choices = match change_set
        .item(&Value::from("configuration"))?
        .item(&Value::from(0))?
        .item(&Value::from("choices"))?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let new_choices = match change_set
        .item(&Value::from("configuration"))?
        .item(&Value::from(1))?
        .item(&Value::from("choices"))?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let removed_choices = php::array_diff_key(&[&old_choices, &new_choices])?;
    if removed_choices.is_truthy() {
        this.call(
            "removeValues",
            &[&entity_manager, &php::array_keys(&[&removed_choices])?],
        )?;
    }
    Ok(Value::Null)
}

/// `removeValues()`.
fn remove_values(this: &Value, args: &[Value]) -> Outcome {
    let entity_manager = &args[0];
    let choice_keys = &args[1];
    let product_attribute_value_repository =
        entity_manager.call("getRepository", &[&this.get("productAttributeValueClass")?])?;
    for (_, choice_key) in choice_keys.pairs()? {
        let product_attribute_values =
            product_attribute_value_repository.call("findByJsonChoiceKey", &[&choice_key])?;
        for (_, product_attribute_value) in product_attribute_values.pairs()? {
            let new_value = php::array_diff(&[
                &product_attribute_value.call("getValue", &[])?,
                &Value::from(php_array![choice_key.clone()]),
            ])?;
            if new_value.is_truthy() {
                product_attribute_value.call("setValue", &[&new_value])?;
                continue;
            }
            entity_manager.call("remove", &[&product_attribute_value])?;
        }
    }
    entity_manager.call("flush", &[])?;
    Ok(Value::Null)
}
