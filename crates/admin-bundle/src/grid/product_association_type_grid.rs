//! `ProductAssociationTypeGrid`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Grid/ProductAssociationTypeGrid.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Grid\ProductAssociationTypeGrid";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Grid\ProductAssociationTypeGridInterface"])
        .import(&[r"Sylius\Component\Grid\Builder\GridBuilderInterface"])
        .method("__invoke(GridBuilderInterface $gridBuilder): void", invoke)
        .register();
}

/// `__invoke()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn invoke(_: &Value, args: &[Value]) -> Outcome {
    let grid_builder = &args[0];
    grid_builder
        .call(
            "setRepositoryMethod",
            &[
                &Value::from("createListQueryBuilder"),
                &Value::from(php_array![
                    "expr:service('sylius.context.locale').getLocaleCode()"
                ]),
            ],
        )?
        .call("addOrderBy", &[&Value::from("code"), &Value::from("asc")])?
        .call("setLimits", &[&Value::from(php_array![10, 25, 50])])?
        .call(
            "withFields",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("name"),
                        &Value::from("@SyliusAdmin/shared/grid/field/name.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.name")])?
                .call(
                    "withOptions",
                    &[&Value::from(
                        php_array!["vars" => Value::from(php_array!["th_class" => "w-75"])],
                    )],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Field\TwigField",
                    "create",
                    &[
                        &Value::from("code"),
                        &Value::from("@SyliusAdmin/shared/grid/field/code.html.twig"),
                    ],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.code")])?
                .call("setSortable", &[&Value::from(true)])?
                .call(
                    "withOptions",
                    &[&Value::from(
                        php_array!["vars" => Value::from(php_array!["th_class" => "w-25"])],
                    )],
                )?,
            ],
        )?
        .call(
            "withFilters",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
                    "create",
                    &[&Value::from("code"), &Value::from("string")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.code")])?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Filter\Filter",
                    "create",
                    &[&Value::from("name"), &Value::from("string")],
                )?
                .call("setLabel", &[&Value::from("sylius.ui.name")])?
                .call(
                    "setOptions",
                    &[&Value::from(
                        php_array!["fields" => Value::from(php_array!["translation.name"])],
                    )],
                )?,
            ],
        )?
        .call(
            "withMainActions",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Action\CreateAction",
                "create",
                &[],
            )?],
        )?
        .call(
            "withItemActions",
            &[
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Action\UpdateAction",
                    "create",
                    &[],
                )?,
                &call_static(
                    r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction",
                    "create",
                    &[],
                )?,
            ],
        )?
        .call(
            "withBulkActions",
            &[&call_static(
                r"Sylius\Bundle\GridBundle\Builder\Action\DeleteAction",
                "create",
                &[],
            )?],
        )?;
    Ok(Value::Null)
}
