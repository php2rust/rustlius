//! `CreatePaginatorTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Doctrine/ORM/CreatePaginatorTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn create_paginator(class: Class) -> Class {
    class
        .method(
            "createPaginator(array $criteria = [], array $sorting = []): iterable",
            create_paginator_method,
        )
        .method(
            "protected getPaginator(\
                 \\Doctrine\\ORM\\QueryBuilder $queryBuilder): \
                 \\Pagerfanta\\PagerfantaInterface",
            get_paginator,
        )
        .method(
            r"protected getArrayPaginator($objects): \Pagerfanta\PagerfantaInterface",
            get_array_paginator,
        )
        .method(
            "protected applyCriteria(\
                 \\Doctrine\\ORM\\QueryBuilder $queryBuilder, array $criteria = []): void",
            apply_criteria,
        )
        .method(
            "protected applySorting(\
                 \\Doctrine\\ORM\\QueryBuilder $queryBuilder, array $sorting = []): void",
            apply_sorting,
        )
        .method(
            "protected getPropertyName(string $name): string",
            get_property_name,
        )
}

/// `createPaginator()`.
fn create_paginator_method(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let sorting = &args[1];
    let query_builder = this.call("createQueryBuilder", &[&Value::from("o")])?;
    this.call("applyCriteria", &[&query_builder, criteria])?;
    this.call("applySorting", &[&query_builder, sorting])?;
    this.call("getPaginator", &[&query_builder])
}

/// `getPaginator()`.
fn get_paginator(_: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    if !php::class_exists(&[&Value::from(r"Pagerfanta\Doctrine\ORM\QueryAdapter")])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "You can not use the \"paginator\" if Pargefanta Doctrine ORM Adapter is not \
                 available. Try running \"composer require pagerfanta/doctrine-orm-adapter\".",
            )],
        )?);
    }
    construct(
        r"Pagerfanta\Pagerfanta",
        &[&construct(
            r"Pagerfanta\Doctrine\ORM\QueryAdapter",
            &[query_builder, &Value::from(false), &Value::from(false)],
        )?],
    )
}

/// `getArrayPaginator()`.
fn get_array_paginator(_: &Value, args: &[Value]) -> Outcome {
    let objects = &args[0];
    construct(
        r"Pagerfanta\Pagerfanta",
        &[&construct(r"Pagerfanta\Adapter\ArrayAdapter", &[objects])?],
    )
}

/// `applyCriteria()`.
fn apply_criteria(this: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    let criteria = &args[1];
    for (property, value) in criteria.pairs()? {
        if !php::in_array(&[
            &property,
            &php::array_merge(&[
                &this
                    .call("getClassMetadata", &[])?
                    .call("getAssociationNames", &[])?,
                &this
                    .call("getClassMetadata", &[])?
                    .call("getFieldNames", &[])?,
            ])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            continue;
        }
        let name = this.call("getPropertyName", &[&property])?;
        if value.is_null() {
            query_builder.call(
                "andWhere",
                &[&query_builder.call("expr", &[])?.call("isNull", &[&name])?],
            )?;
        } else if php::is_array(&[&value])?.is_truthy() {
            query_builder.call(
                "andWhere",
                &[&query_builder
                    .call("expr", &[])?
                    .call("in", &[&name, &value])?],
            )?;
        } else if !same(&Value::from(""), &value) {
            let parameter = php::str_replace(&[&Value::from("."), &Value::from("_"), &property])?;
            query_builder
                .call(
                    "andWhere",
                    &[&query_builder.call("expr", &[])?.call(
                        "eq",
                        &[&name, &php::concat(&[&Value::from(":"), &parameter])?],
                    )?],
                )?
                .call("setParameter", &[&parameter, &value])?;
        }
    }
    Ok(Value::Null)
}

/// `applySorting()`.
fn apply_sorting(this: &Value, args: &[Value]) -> Outcome {
    let query_builder = &args[0];
    let sorting = &args[1];
    for (property, order) in sorting.pairs()? {
        if !php::in_array(&[
            &property,
            &php::array_merge(&[
                &this
                    .call("getClassMetadata", &[])?
                    .call("getAssociationNames", &[])?,
                &this
                    .call("getClassMetadata", &[])?
                    .call("getFieldNames", &[])?,
            ])?,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            continue;
        }
        if order.is_truthy() {
            query_builder.call(
                "addOrderBy",
                &[&this.call("getPropertyName", &[&property])?, &order],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `getPropertyName()`.
fn get_property_name(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if !php::str_contains(&[name, &Value::from(".")])?.is_truthy() {
        return php::concat(&[&Value::from("o"), &Value::from("."), name]);
    }
    Ok(name.clone())
}
