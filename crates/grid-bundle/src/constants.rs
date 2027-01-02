//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    constants(
        r"Sylius\Bundle\GridBundle\Builder\Filter\StringFilter",
        &[],
        &[
            ("NAME", Value::from("string")),
            ("TYPE_EQUAL", Value::from("equal")),
            ("TYPE_NOT_EQUAL", Value::from("not_equal")),
            ("TYPE_EMPTY", Value::from("empty")),
            ("TYPE_NOT_EMPTY", Value::from("not_empty")),
            ("TYPE_CONTAINS", Value::from("contains")),
            ("TYPE_NOT_CONTAINS", Value::from("not_contains")),
            ("TYPE_STARTS_WITH", Value::from("starts_with")),
            ("TYPE_ENDS_WITH", Value::from("ends_with")),
            ("TYPE_IN", Value::from("in")),
            ("TYPE_NOT_IN", Value::from("not_in")),
        ],
    );
    constants(
        r"Sylius\Bundle\GridBundle\Doctrine\DBAL\Driver",
        &[],
        &[("NAME", Value::from("doctrine/dbal"))],
    );
    constants(
        r"Sylius\Component\Grid\Data\DataSourceInterface",
        &[],
        &[
            ("CONDITION_AND", Value::from("and")),
            ("CONDITION_OR", Value::from("or")),
        ],
    );
    constants(
        r"Sylius\Bundle\GridBundle\Doctrine\DataSourceInterface",
        &[r"Sylius\Component\Grid\Data\DataSourceInterface"],
        &[],
    );
    constants(
        r"Sylius\Bundle\GridBundle\Doctrine\ORM\Driver",
        &[],
        &[("NAME", Value::from("doctrine/orm"))],
    );
    constants(
        r"Sylius\Bundle\GridBundle\Doctrine\PHPCRODM\Driver",
        &[],
        &[
            ("NAME", Value::from("doctrine/phpcr-odm")),
            ("QB_SOURCE_ALIAS", Value::from("o")),
        ],
    );
    constants(
        r"Sylius\Bundle\GridBundle\Doctrine\PHPCRODM\ExtraComparison",
        &[],
        &[
            ("NOT_CONTAINS", Value::from("NOT_CONTAINS")),
            ("IS_NULL", Value::from("IS_NULL")),
            ("IS_NOT_NULL", Value::from("IS_NOT_NULL")),
        ],
    );
    constants(
        r"Sylius\Bundle\GridBundle\SyliusGridBundle",
        &[],
        &[
            ("DRIVER_DOCTRINE_ORM", Value::from("doctrine/orm")),
            (
                "DRIVER_DOCTRINE_PHPCR_ODM",
                Value::from("doctrine/phpcr-odm"),
            ),
        ],
    );
    constants(
        r"Sylius\Component\Grid\Attribute\AsField",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.grid_field"))],
    );
    constants(
        r"Sylius\Component\Grid\Attribute\AsFilter",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.grid_filter"))],
    );
    constants(
        r"Sylius\Component\Grid\Builder\ActionGroup\ActionGroupInterface",
        &[],
        &[
            ("MAIN_GROUP", Value::from("main")),
            ("ITEM_GROUP", Value::from("item")),
            ("SUB_ITEM_GROUP", Value::from("subitem")),
            ("BULK_GROUP", Value::from("bulk")),
        ],
    );
    constants(
        r"Sylius\Component\Grid\Definition\ArrayToDefinitionConverter",
        &[],
        &[("EVENT_NAME", Value::from("sylius.grid.%s"))],
    );
    constants(
        r"Sylius\Component\Grid\Filter\BooleanFilter",
        &[],
        &[
            ("TRUE", Value::from("true")),
            ("FALSE", Value::from("false")),
        ],
    );
    constants(
        r"Sylius\Component\Grid\Filter\DateFilter",
        &[],
        &[
            ("NAME", Value::from("date")),
            ("DEFAULT_INCLUSIVE_FROM", Value::Bool(true)),
            ("DEFAULT_INCLUSIVE_TO", Value::Bool(false)),
        ],
    );
    constants(
        r"Sylius\Component\Grid\Filter\ExistsFilter",
        &[],
        &[("TRUE", Value::Bool(true)), ("FALSE", Value::Bool(false))],
    );
    constants(
        r"Sylius\Component\Grid\Filter\MoneyFilter",
        &[],
        &[("DEFAULT_SCALE", Value::Int(2))],
    );
    constants(
        r"Sylius\Component\Grid\Filter\NumericRangeFilter",
        &[],
        &[
            ("DEFAULT_SCALE", Value::Int(0)),
            ("DEFAULT_ROUNDING_MODE", Value::Int(6)),
            ("DEFAULT_INCLUSIVE_FROM", Value::Bool(true)),
            ("DEFAULT_INCLUSIVE_TO", Value::Bool(true)),
        ],
    );
    constants(
        r"Sylius\Component\Grid\Filter\StringFilter",
        &[],
        &[
            ("NAME", Value::from("string")),
            ("TYPE_EQUAL", Value::from("equal")),
            ("TYPE_NOT_EQUAL", Value::from("not_equal")),
            ("TYPE_EMPTY", Value::from("empty")),
            ("TYPE_NOT_EMPTY", Value::from("not_empty")),
            ("TYPE_CONTAINS", Value::from("contains")),
            ("TYPE_NOT_CONTAINS", Value::from("not_contains")),
            ("TYPE_STARTS_WITH", Value::from("starts_with")),
            ("TYPE_ENDS_WITH", Value::from("ends_with")),
            ("TYPE_MEMBER_OF", Value::from("member_of")),
            ("TYPE_IN", Value::from("in")),
            ("TYPE_NOT_IN", Value::from("not_in")),
        ],
    );
}
