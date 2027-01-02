//! `CustomerOrderGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/CustomerOrderGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\CustomerOrderGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\CustomerOrderGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call(
            "setRepositoryMethod",
            &[
                &Value::from("createByCustomerIdCriteriaAwareQueryBuilder"),
                &Value::from(php_array!["criteria" => Value::Null, "customerId" => "$id"]),
            ],
        )?
        .call("extends", &[&Value::from("sylius_admin_order")])?
        .call(
            "addOrderBy",
            &[&Value::from("number"), &Value::from("desc")],
        )?
        .call(
            "withFields",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Field\StringField",
                "create",
                &[&Value::from("customer")],
            )?
            .call("setEnabled", &[&Value::from(false)])?],
        )?
        .call(
            "withFilters",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
                "create",
                &[&Value::from("customer"), &Value::from("string")],
            )?
            .call("setEnabled", &[&Value::from(false)])?],
        )?;
    Ok(Value::Null)
}
