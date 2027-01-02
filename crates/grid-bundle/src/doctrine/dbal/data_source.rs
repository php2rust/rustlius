//! `DataSource`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/DBAL/DataSource.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\DBAL\DataSource";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\GridBundle\Doctrine\DataSourceInterface",
            r"Sylius\Component\Grid\Data\DataSourceInterface",
        ])
        .import(&[
            r"Doctrine\DBAL\Query\QueryBuilder",
            r"Sylius\Component\Grid\Data\ExpressionBuilderInterface",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private QueryBuilder $queryBuilder")
        .property("private ExpressionBuilderInterface $expressionBuilder")
        .method("__construct(QueryBuilder $queryBuilder)", constructor)
        .method(
            "restrict($expression, string $condition = 'and'): void",
            restrict,
        )
        .getter("getQueryBuilder(): QueryBuilder", "queryBuilder")
        .getter(
            "getExpressionBuilder(): ExpressionBuilderInterface",
            "expressionBuilder",
        )
        .method("getData(Parameters $parameters)", get_data)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    this.set("queryBuilder", query_builder.clone())?;
    this.set(
        "expressionBuilder",
        construct(
            r"Sylius\Bundle\GridBundle\Doctrine\DBAL\ExpressionBuilder",
            &[query_builder],
        )?,
    )?;
    Ok(Value::Null)
}

/// `restrict()`.
fn restrict(this: &Value, args: &[Value]) -> Outcome {
    let expression = &args[0];
    let condition = &args[1];
    {
        let subject = condition.clone();
        if loose(&subject, &Value::from("and")) {
            this.get("queryBuilder")?.call("andWhere", &[expression])?;
        } else if loose(&subject, &Value::from("or")) {
            this.get("queryBuilder")?.call("orWhere", &[expression])?;
        }
    }
    Ok(Value::Null)
}

/// `getData()`.
fn get_data(this: &Value, args: &[Value]) -> Outcome {
    let parameters = &args[0];
    if !php::class_exists(&[&Value::from(r"Pagerfanta\Doctrine\DBAL\QueryAdapter")])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Pagerfanta DBAL adapter is not available. Try running \"composer require \
                 pagerfanta/doctrine-dbal-adapter\".",
            )],
        )?);
    }
    let mut page = parameters.call("get", &[&Value::from("page"), &Value::from(1)])?;
    page = php::intval(&page);
    let count_query_builder_modifier = php::closure(move |args| {
        let query_builder = &args[0];
        query_builder
            .call(
                "select",
                &[&Value::from("COUNT(DISTINCT o.id) AS total_results")],
            )?
            .call("setMaxResults", &[&Value::from(1)])?;
        Ok(Value::Null)
    });
    let paginator = construct(
        r"Pagerfanta\Pagerfanta",
        &[&construct(
            r"Pagerfanta\Doctrine\DBAL\QueryAdapter",
            &[&this.get("queryBuilder")?, &count_query_builder_modifier],
        )?],
    )?;
    paginator.call("setNormalizeOutOfRangePages", &[&Value::from(true)])?;
    paginator.call(
        "setCurrentPage",
        &[&if ops::less(&Value::from(0), &page) {
            page.clone()
        } else {
            Value::from(1)
        }],
    )?;
    Ok(paginator)
}
