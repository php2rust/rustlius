//! `OrderItemQuantityDataMapper`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form/DataMapper/OrderItemQuantityDataMapper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Form\DataMapper\OrderItemQuantityDataMapper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Form\DataMapperInterface"])
        .import(&[
            r"Sylius\Component\Order\Modifier\OrderItemQuantityModifierInterface",
            r"Symfony\Component\Form\DataMapperInterface",
        ])
        .property("private OrderItemQuantityModifierInterface $orderItemQuantityModifier")
        .property("private DataMapperInterface $propertyPathDataMapper")
        .method(
            "__construct(\
                 OrderItemQuantityModifierInterface $orderItemQuantityModifier, \
                 DataMapperInterface $propertyPathDataMapper)",
            constructor,
        )
        .method("mapDataToForms($viewData, $forms): void", map_data_to_forms)
        .method("mapFormsToData($forms, $viewData)", map_forms_to_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("orderItemQuantityModifier", args[0].clone())?;
    this.set("propertyPathDataMapper", args[1].clone())?;
    Ok(Value::Null)
}

/// `mapDataToForms()`.
fn map_data_to_forms(this: &Value, args: &[Value]) -> Outcome {
    let view_data = &args[0];
    let forms = &args[1];
    this.get("propertyPathDataMapper")?
        .call("mapDataToForms", &[view_data, forms])?;
    Ok(Value::Null)
}

/// `mapFormsToData()`, which gives the changed `$viewData` back.
fn map_forms_to_data(this: &Value, args: &[Value]) -> Outcome {
    let view_data = &args[1];
    let mut others = Vec::new();
    for (_, form) in args[0].pairs()? {
        if form.call("getName", &[])? == Value::from("quantity") {
            let quantity = php::intval(&form.call("getData", &[])?);
            this.get("orderItemQuantityModifier")?
                .call("modify", &[view_data, &quantity])?;
        } else {
            others.push(form);
        }
    }
    if others.is_empty() {
        return Ok(view_data.clone());
    }
    let others = collection::of(PhpArray::list(others));
    this.get("propertyPathDataMapper")?
        .call("mapFormsToData", &[&others, view_data])
}
