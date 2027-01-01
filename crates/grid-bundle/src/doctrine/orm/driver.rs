//! `Driver`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/ORM/Driver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\ORM\Driver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\DriverInterface"])
        .import(&[
            r"Doctrine\Persistence\ManagerRegistry",
            r"Sylius\Component\Grid\Data\DataSourceInterface",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private ManagerRegistry $managerRegistry")
        .setter(
            "__construct(ManagerRegistry $managerRegistry)",
            "managerRegistry",
        )
        .method(
            "getDataSource(array $configuration, Parameters $parameters): DataSourceInterface",
            get_data_source,
        )
        .register();
}

/// `getDataSource()`.
fn get_data_source(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    let result_query_builder;
    if !php::array_key_exists(&[&Value::from("class"), configuration])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "Missing configuration: when using the ORM driver for a grid, you must define \
                 the \"class\" option.",
            )],
        )?);
    }
    let class = configuration.item(&Value::from("class"))?;
    let manager = this
        .get("managerRegistry")?
        .call("getManagerForClass", &[&class])?;
    if manager.is_null() {
        return Err(php::exception(
            r"Sylius\Component\Grid\Exception\RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Doctrine ORM manager for class \"%s\" not found."),
                &class,
            ])?],
        )?);
    }
    let repository = manager.call("getRepository", &[&class])?;
    let fetch_join_collection = match configuration
        .item(&Value::from("pagination"))?
        .item(&Value::from("fetch_join_collection"))?
    {
        Value::Null => Value::from(true),
        value => value,
    };
    let use_output_walkers = match configuration
        .item(&Value::from("pagination"))?
        .item(&Value::from("use_output_walkers"))?
    {
        Value::Null => Value::from(true),
        value => value,
    };
    if !configuration
        .item(&Value::from("repository"))?
        .has_item(&Value::from("method"))?
    {
        return construct(
            r"Sylius\Bundle\GridBundle\Doctrine\ORM\DataSource",
            &[
                &repository.call("createQueryBuilder", &[&Value::from("o")])?,
                &fetch_join_collection,
                &use_output_walkers,
            ],
        );
    }
    let repository_arguments = match configuration
        .item(&Value::from("repository"))?
        .item(&Value::from("arguments"))?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    let arguments = php::array_values(&[&repository_arguments])?;
    let mut method = configuration
        .item(&Value::from("repository"))?
        .item(&Value::from("method"))?;
    if php::is_array(&[&method])?.is_truthy() && same(&Value::from(2), &php::count(&[&method])?) {
        let query_builder = method.item(&Value::from(0))?;
        method = method.item(&Value::from(1))?;
        result_query_builder = query_builder.call(
            &method.text()?,
            &php::values(&arguments)?.iter().collect::<Vec<_>>(),
        )?;
        return construct(
            r"Sylius\Bundle\GridBundle\Doctrine\ORM\DataSource",
            &[
                &result_query_builder,
                &fetch_join_collection,
                &use_output_walkers,
            ],
        );
    }
    result_query_builder = repository.call(
        &method.text()?,
        &php::values(&arguments)?.iter().collect::<Vec<_>>(),
    )?;
    construct(
        r"Sylius\Bundle\GridBundle\Doctrine\ORM\DataSource",
        &[
            &result_query_builder,
            &fetch_join_collection,
            &use_output_walkers,
        ],
    )
}
