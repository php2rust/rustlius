//! `Driver`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/DBAL/Driver.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\DBAL\Driver";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Data\DriverInterface"])
        .import(&[
            r"Doctrine\DBAL\Connection",
            r"Sylius\Component\Grid\Data\DataSourceInterface",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private Connection $connection")
        .setter("__construct(Connection $connection)", "connection")
        .method(
            "getDataSource(array $configuration, Parameters $parameters): DataSourceInterface",
            get_data_source,
        )
        .register();
}

/// `getDataSource()`.
fn get_data_source(this: &Value, args: &[Value]) -> Outcome {
    let configuration = &args[0];
    if !php::array_key_exists(&[&Value::from("table"), configuration])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("\"table\" must be configured.")],
        )?);
    }
    let query_builder = this.get("connection")?.call("createQueryBuilder", &[])?;
    query_builder.call("select", &[&Value::from("o.*")])?.call(
        "from",
        &[
            &configuration.item(&Value::from("table"))?,
            &Value::from("o"),
        ],
    )?;
    for (column, alias) in configuration.item(&Value::from("aliases"))?.pairs()? {
        query_builder.call(
            "addSelect",
            &[&php::sprintf(&[
                &Value::from("o.%s as %s"),
                &column,
                &alias,
            ])?],
        )?;
    }
    construct(
        r"Sylius\Bundle\GridBundle\Doctrine\DBAL\DataSource",
        &[&query_builder],
    )
}
