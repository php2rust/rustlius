//! `ZoneRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AddressingBundle/Repository/ZoneRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AddressingBundle\Repository\ZoneRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Addressing\Repository\ZoneRepositoryInterface"])
        .import(&[
            r"Doctrine\ORM\QueryBuilder",
            r"Sylius\Component\Addressing\Model\AddressInterface",
            r"Sylius\Component\Addressing\Model\ZoneInterface",
        ])
        .method(
            "findOneByAddressAndType(\
                 AddressInterface $address, string $type, ?string $scope = null): \
                 ?ZoneInterface",
            find_one_by_address_and_type,
        )
        .method(
            "findByAddress(AddressInterface $address, ?string $scope = null): array",
            find_by_address,
        )
        .method(
            "createByAddressQueryBuilder(\
                 AddressInterface $address, ?string $scope = null): QueryBuilder",
            create_by_address_query_builder,
        )
        .method(
            "findByMembers(array $members, ?string $scope = null): array",
            find_by_members,
        )
        .register();
}

/// `findOneByAddressAndType()`.
fn find_one_by_address_and_type(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let type_ = &args[1];
    let scope = &args[2];
    let query_builder = this.call("createByAddressQueryBuilder", &[address, scope])?;
    query_builder
        .call(
            "andWhere",
            &[&query_builder
                .call("expr", &[])?
                .call("eq", &[&Value::from("o.type"), &Value::from(":type")])?],
        )?
        .call("setParameter", &[&Value::from("type"), type_])?
        .call("setMaxResults", &[&Value::from(1)])?
        .call(
            "addOrderBy",
            &[&Value::from("o.priority"), &Value::from("DESC")],
        )?;
    query_builder
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}

/// `findByAddress()`.
fn find_by_address(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let scope = &args[1];
    this.call("createByAddressQueryBuilder", &[address, scope])?
        .call("getQuery", &[])?
        .call("getResult", &[])
}

/// `createByAddressQueryBuilder()`.
fn create_by_address_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let address = &args[0];
    let scope = &args[1];
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("o"), &Value::from("members")])?
        .call(
            "leftJoin",
            &[&Value::from("o.members"), &Value::from("members")],
        )?;
    if !scope.is_null() {
        query_builder
            .call(
                "andWhere",
                &[&query_builder
                    .call("expr", &[])?
                    .call("in", &[&Value::from("o.scope"), &Value::from(":scopes")])?],
            )?
            .call(
                "setParameter",
                &[
                    &Value::from("scopes"),
                    &php::array_unique(&[&Value::from(php_array![scope.clone(), "all"])])?,
                ],
            )?;
    }
    let mut or_conditions = Value::from(PhpArray::new());
    if !address.call("getCountryCode", &[])?.is_null() {
        php::assign(
            &mut or_conditions,
            &[None],
            query_builder.call("expr", &[])?.call(
                "andX",
                &[
                    &query_builder
                        .call("expr", &[])?
                        .call("eq", &[&Value::from("o.type"), &Value::from(":country")])?,
                    &query_builder.call("expr", &[])?.call(
                        "eq",
                        &[&Value::from("members.code"), &Value::from(":countryCode")],
                    )?,
                ],
            )?,
        )?;
        query_builder.call(
            "setParameter",
            &[&Value::from("country"), &Value::from("country")],
        )?;
        query_builder.call(
            "setParameter",
            &[
                &Value::from("countryCode"),
                &address.call("getCountryCode", &[])?,
            ],
        )?;
    }
    if !address.call("getProvinceCode", &[])?.is_null() {
        php::assign(
            &mut or_conditions,
            &[None],
            query_builder.call("expr", &[])?.call(
                "andX",
                &[
                    &query_builder
                        .call("expr", &[])?
                        .call("eq", &[&Value::from("o.type"), &Value::from(":province")])?,
                    &query_builder.call("expr", &[])?.call(
                        "eq",
                        &[&Value::from("members.code"), &Value::from(":provinceCode")],
                    )?,
                ],
            )?,
        )?;
        query_builder.call(
            "setParameter",
            &[&Value::from("province"), &Value::from("province")],
        )?;
        query_builder.call(
            "setParameter",
            &[
                &Value::from("provinceCode"),
                &address.call("getProvinceCode", &[])?,
            ],
        )?;
    }
    if !same(&or_conditions, &Value::from(PhpArray::new())) {
        query_builder.call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "orX",
                &php::values(&or_conditions)?.iter().collect::<Vec<_>>(),
            )?],
        )?;
    }
    Ok(query_builder)
}

/// `findByMembers()`.
fn find_by_members(this: &Value, args: &[Value]) -> Outcome {
    let members = &args[0];
    let scope = &args[1];
    let zones_codes = php::array_map(&[
        &php::closure(move |args| {
            let zone = &args[0];
            zone.call("getCode", &[])
        }),
        members,
    ])?;
    let query_builder = this
        .call("createQueryBuilder", &[&Value::from("o")])?
        .call("select", &[&Value::from("o"), &Value::from("members")])?
        .call(
            "leftJoin",
            &[&Value::from("o.members"), &Value::from("members")],
        )?;
    if !scope.is_null() {
        query_builder
            .call(
                "andWhere",
                &[&query_builder
                    .call("expr", &[])?
                    .call("in", &[&Value::from("o.scope"), &Value::from(":scopes")])?],
            )?
            .call(
                "setParameter",
                &[
                    &Value::from("scopes"),
                    &php::array_unique(&[&Value::from(php_array![scope.clone(), "all"])])?,
                ],
            )?;
    }
    query_builder
        .call("andWhere", &[&Value::from("o.type = :type")])?
        .call(
            "andWhere",
            &[&query_builder.call("expr", &[])?.call(
                "in",
                &[&Value::from("members.code"), &Value::from(":zones")],
            )?],
        )?
        .call(
            "setParameter",
            &[&Value::from("type"), &Value::from("zone")],
        )?
        .call("setParameter", &[&Value::from("zones"), &zones_codes])?;
    query_builder.call("getQuery", &[])?.call("getResult", &[])
}
