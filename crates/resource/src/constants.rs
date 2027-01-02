//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\ResourceBundle\DependencyInjection\Driver\Doctrine\DoctrineORMDriver",
        &[],
        &[(
            "GENERIC_ENTITIES_PARAMETER",
            Value::from("sylius.doctrine.orm.container_repository_factory.entities"),
        )],
    );
    constants(
        r"Sylius\Bundle\ResourceBundle\DependencyInjection\PagerfantaConfiguration",
        &[],
        &[(
            "EXCEPTION_STRATEGY_TO_HTTP_NOT_FOUND",
            Value::from("to_http_not_found"),
        )],
    );
    constants(
        r"Sylius\Bundle\ResourceBundle\ResourceBundleInterface",
        &[],
        &[
            ("MAPPING_XML", Value::from("xml")),
            ("MAPPING_YAML", Value::from("yaml")),
            ("MAPPING_ANNOTATION", Value::from("annotation")),
            ("STATE_MACHINE_SYMFONY", Value::from("symfony")),
            ("STATE_MACHINE_WINZOU", Value::from("winzou")),
        ],
    );
    constants(
        r"Sylius\Bundle\ResourceBundle\SyliusResourceBundle",
        &[],
        &[
            ("DRIVER_DOCTRINE_ORM", Value::from("doctrine/orm")),
            (
                "DRIVER_DOCTRINE_MONGODB_ODM",
                Value::from("doctrine/mongodb-odm"),
            ),
            (
                "DRIVER_DOCTRINE_PHPCR_ODM",
                Value::from("doctrine/phpcr-odm"),
            ),
            ("NO_DRIVER", Value::Bool(false)),
        ],
    );
    constants(
        r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
        &[],
        &[
            ("ORDER_ASCENDING", Value::from("ASC")),
            ("ORDER_DESCENDING", Value::from("DESC")),
        ],
    );
    constants(
        r"Sylius\Resource\Metadata\Resource\Factory\CachedResourceClassListFactory",
        &[],
        &[("CACHE_KEY", Value::from("resource_class_list"))],
    );
    constants(
        r"Sylius\Resource\Metadata\Resource\Factory\CachedResourceMetadataCollectionFactory",
        &[],
        &[(
            "CACHE_KEY_PREFIX",
            Value::from("sylius_resource_metadata_collection_"),
        )],
    );
    constants(
        r"Sylius\Resource\ResourceActions",
        &[],
        &[
            ("SHOW", Value::from("show")),
            ("INDEX", Value::from("index")),
            ("CREATE", Value::from("create")),
            ("UPDATE", Value::from("update")),
            ("DELETE", Value::from("delete")),
            ("BULK_DELETE", Value::from("bulk_delete")),
        ],
    );
    constants(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[],
        &[
            ("TYPE_ERROR", Value::from("error")),
            ("TYPE_WARNING", Value::from("warning")),
            ("TYPE_INFO", Value::from("info")),
            ("TYPE_SUCCESS", Value::from("success")),
        ],
    );
    constants(
        r"Sylius\Resource\Symfony\Routing\RedirectHandlerInterface",
        &[],
        &[("REFERER", Value::from("referer"))],
    );
}
