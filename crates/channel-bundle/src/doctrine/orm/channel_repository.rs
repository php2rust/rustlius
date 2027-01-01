//! `ChannelRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ChannelBundle/Doctrine/ORM/ChannelRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ChannelBundle\Doctrine\ORM\ChannelRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Channel\Repository\ChannelRepositoryInterface"])
        .import(&[r"Sylius\Component\Channel\Model\ChannelInterface"])
        .method(
            "findOneByHostname(string $hostname): ?ChannelInterface",
            find_one_by_hostname,
        )
        .method(
            "findOneEnabledByHostname(string $hostname): ?ChannelInterface",
            find_one_enabled_by_hostname,
        )
        .method(
            "findOneByCode(string $code): ?ChannelInterface",
            find_one_by_code,
        )
        .method("findByName(string $name): iterable", find_by_name)
        .method("findAllWithBasicData(): iterable", find_all_with_basic_data)
        .method("findEnabled(): iterable", find_enabled)
        .method("countAll(): int", count_all)
        .register();
}

/// `findOneByHostname()`.
fn find_one_by_hostname(this: &Value, args: &[Value]) -> Outcome {
    let hostname = &args[0];
    this.call(
        "findOneBy",
        &[
            &Value::from(php_array!["hostname" => hostname.clone()]),
            &Value::from(php_array!["id" => "ASC"]),
        ],
    )
}

/// `findOneEnabledByHostname()`.
fn find_one_enabled_by_hostname(this: &Value, args: &[Value]) -> Outcome {
    let hostname = &args[0];
    this.call(
        "findOneBy",
        &[
            &Value::from(php_array!["hostname" => hostname.clone(), "enabled" => true]),
            &Value::from(php_array!["id" => "ASC"]),
        ],
    )
}

/// `findOneByCode()`.
fn find_one_by_code(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    this.call(
        "findOneBy",
        &[
            &Value::from(php_array!["code" => code.clone()]),
            &Value::from(php_array!["id" => "ASC"]),
        ],
    )
}

/// `findByName()`.
fn find_by_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    this.call(
        "findBy",
        &[
            &Value::from(php_array!["name" => name.clone()]),
            &Value::from(php_array!["id" => "ASC"]),
        ],
    )
}

/// `findAllWithBasicData()`.
fn find_all_with_basic_data(this: &Value, _: &[Value]) -> Outcome {
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call(
            "select",
            &[&Value::from(php_array!["o.code", "o.name", "o.hostname"])],
        )?
        .call("getQuery", &[])?
        .call("getResult", &[&Value::from(2)])
}

/// `findEnabled()`.
fn find_enabled(this: &Value, _: &[Value]) -> Outcome {
    let enabled_channels = this.call("findBy", &[&Value::from(php_array!["enabled" => true])])?;
    Ok(enabled_channels)
}

/// `countAll()`.
fn count_all(this: &Value, _: &[Value]) -> Outcome {
    this.call("count", &[&Value::from(PhpArray::new())])
}
