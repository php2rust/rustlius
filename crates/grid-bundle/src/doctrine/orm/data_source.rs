//! `DataSource`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Doctrine/ORM/DataSource.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Doctrine\ORM\DataSource";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\GridBundle\Doctrine\DataSourceInterface",
            r"Sylius\Component\Grid\Data\DataSourceInterface",
        ])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Grid\Data\ExpressionBuilderInterface",
            r"Sylius\Component\Grid\Parameters",
        ])
        .property("private QueryBuilder $queryBuilder")
        .property("private ExpressionBuilderInterface $expressionBuilder")
        .property("private bool $fetchJoinCollection")
        .property("private bool $useOutputWalkers")
        .method(
            "__construct(\
                 QueryBuilder $queryBuilder, bool $fetchJoinCollection, bool \
                 $useOutputWalkers)",
            constructor,
        )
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
    let fetch_join_collection = &args[1];
    let use_output_walkers = &args[2];
    this.set("queryBuilder", query_builder.clone())?;
    this.set(
        "expressionBuilder",
        construct(
            r"Sylius\Bundle\GridBundle\Doctrine\ORM\ExpressionBuilder",
            &[query_builder],
        )?,
    )?;
    this.set("fetchJoinCollection", fetch_join_collection.clone())?;
    this.set("useOutputWalkers", use_output_walkers.clone())?;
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
    if !php::class_exists(&[&Value::from(r"Pagerfanta\Doctrine\ORM\QueryAdapter")])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Pagerfanta ORM adapter is not available. Try running \"composer require \
                 pagerfanta/doctrine-orm-adapter\".",
            )],
        )?);
    }
    let mut page = parameters.call("get", &[&Value::from("page"), &Value::from(1)])?;
    page = php::intval(&page);
    let paginator = construct(
        r"Pagerfanta\Pagerfanta",
        &[&construct(
            r"Pagerfanta\Doctrine\ORM\QueryAdapter",
            &[
                &this.get("queryBuilder")?,
                &this.get("fetchJoinCollection")?,
                &this.get("useOutputWalkers")?,
            ],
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
