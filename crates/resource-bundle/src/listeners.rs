//! The listeners that complete the mapping of the resources.
//!
//! Upstream: sylius/resource-bundle src/Bundle/EventListener/ORMMappedSuperClassSubscriber.php src/Bundle/EventListener/ORMRepositoryClassSubscriber.php src/Bundle/EventListener/ORMTranslatableListener.php

use std::collections::BTreeSet;
use std::sync::Arc;

use orm_listener::Listener;
use package_bundle::service::{add_class, argument, text};
use php_class::Php as _;
use php2rs_compatibility_tools::value::{PhpArray, Thrown, Value, php_array};
use php2rs_doctrine_orm::configuration::Configuration;
use php2rs_doctrine_orm::event::{LifecycleEventArgs, LoadClassMetadataEventArgs};
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_orm::mapping::class_metadata::{ClassMetadataInfo, FETCH_EXTRA_LAZY};
use php2rs_doctrine_persistence::mapping::RuntimeReflectionService;
use php2rs_doctrine_persistence::php_reflection::{ReflectionClass, class_exists, class_parents};
use symfony_dependency_injection::class_metadata::ClassRegistry;

use crate::registry::Registry;

const SUBSCRIBER: &str = "Doctrine\\Common\\EventSubscriber";
const MAPPED_SUPER_CLASS: &str =
    "Sylius\\Bundle\\ResourceBundle\\EventListener\\ORMMappedSuperClassSubscriber";
const REPOSITORY_CLASS: &str =
    "Sylius\\Bundle\\ResourceBundle\\EventListener\\ORMRepositoryClassSubscriber";
const TRANSLATABLE: &str = "Sylius\\Bundle\\ResourceBundle\\EventListener\\ORMTranslatableListener";
const RESOURCE_INTERFACE: &str = "Sylius\\Resource\\Model\\ResourceInterface";
const TRANSLATABLE_INTERFACE: &str = "Sylius\\Resource\\Model\\TranslatableInterface";
const TRANSLATION_INTERFACE: &str = "Sylius\\Resource\\Model\\TranslationInterface";

/// Gives the classes of the listeners their constructors.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, MAPPED_SUPER_CLASS, &[SUBSCRIBER], |arguments| {
        Registry::argument(arguments, MAPPED_SUPER_CLASS, (0, "resourceRegistry"))?;
        Ok(Listener::new(MAPPED_SUPER_CLASS)
            .on("loadClassMetadata", move_associations)
            .into_value())
    });
    add_class(classes, REPOSITORY_CLASS, &[SUBSCRIBER], |arguments| {
        let registry = Registry::argument(arguments, REPOSITORY_CLASS, (0, "resourceRegistry"))?;
        Ok(Listener::new(REPOSITORY_CLASS)
            .on(
                "loadClassMetadata",
                move |args: &LoadClassMetadataEventArgs| {
                    set_repository(&registry, &mut args.get_class_metadata().write());
                    Ok(())
                },
            )
            .into_value())
    });
    add_class(classes, TRANSLATABLE, &[SUBSCRIBER], |arguments| {
        let registry =
            Registry::argument(arguments, TRANSLATABLE, (0, "resourceMetadataRegistry"))?;
        let assigner = argument(arguments, 1, "translatableEntityLocaleAssigner");
        Ok(Listener::new(TRANSLATABLE)
            .on(
                "loadClassMetadata",
                move |args: &LoadClassMetadataEventArgs| {
                    map_translations(&registry, &mut args.get_class_metadata().write())
                },
            )
            .on("postLoad", move |args: &LifecycleEventArgs| {
                let entity = Value::Object(Arc::clone(args.get_object()));
                if entity.is_a(TRANSLATABLE_INTERFACE) {
                    assigner.call("assignLocale", &[&entity])?;
                }
                Ok(())
            })
            .into_value())
    });
}

/// The associations of a mapped superclass that the ORM refuses there:
/// they belong to the entities below it.
fn move_associations(args: &LoadClassMetadataEventArgs) -> Result<(), Thrown> {
    let mut metadata = args.get_class_metadata().write();
    if metadata.is_mapped_superclass {
        if is_resource(&metadata)? {
            for name in own_associations(&metadata) {
                metadata.association_mappings.remove(&name);
            }
        }
        return Ok(());
    }
    add_parent_associations(
        &mut metadata,
        &args.get_object_manager().get_configuration(),
    )
}

fn add_parent_associations(
    metadata: &mut ClassMetadataInfo,
    configuration: &Configuration,
) -> Result<(), Thrown> {
    if !class_exists(&metadata.name) {
        return Ok(());
    }
    let Some(driver) = configuration.get_metadata_driver_impl() else {
        return Err(Thrown::new(
            "InvalidArgumentException",
            "Expected an instance of Doctrine\\Persistence\\Mapping\\Driver\\MappingDriver. Got: NULL",
            0,
        ));
    };
    let mapped: BTreeSet<String> = driver.get_all_class_names()?.into_iter().collect();
    for parent in class_parents(&metadata.name).unwrap_or_default() {
        if !mapped.contains(&parent) {
            continue;
        }
        let loaded = ClassMetadata::new(
            parent.as_str(),
            Some(configuration.get_naming_strategy()),
            None,
        );
        loaded
            .write()
            .wakeup_reflection(&RuntimeReflectionService::new())?;
        driver.load_metadata_for_class(&parent, &loaded)?;
        let loaded = loaded.read();
        if !is_resource(&loaded)? || !loaded.is_mapped_superclass {
            continue;
        }
        for name in own_associations(&loaded) {
            if metadata.association_mappings.contains_key(&name) {
                continue;
            }
            if let Some(mapping) = loaded.association_mappings.get(&name) {
                let mut mapping = mapping.clone();
                mapping.source_entity = metadata.name.clone();
                metadata.association_mappings.insert(name, mapping);
            }
        }
    }
    Ok(())
}

/// The associations that a mapped superclass cannot have: all but
/// many-to-one.
fn own_associations(metadata: &ClassMetadataInfo) -> Vec<String> {
    metadata
        .association_mappings
        .iter()
        .filter(|(_, mapping)| !mapping.is_many_to_one())
        .map(|(name, _)| name.to_owned())
        .collect()
}

fn is_resource(metadata: &ClassMetadataInfo) -> Result<bool, Thrown> {
    implements(metadata.get_reflection_class(), RESOURCE_INTERFACE)
}

fn implements(class: Option<&ReflectionClass>, interface: &str) -> Result<bool, Thrown> {
    class.map_or(Ok(false), |class| class.implements_interface(interface))
}

fn set_repository(registry: &Registry, metadata: &mut ClassMetadataInfo) {
    if let Some(repository) = registry
        .by_class(&metadata.name)
        .and_then(|resource| resource.class("repository"))
    {
        metadata.set_custom_repository_class(Some(&repository));
    }
}

fn map_translations(registry: &Registry, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let class = metadata.get_reflection_class().cloned();
    if class.as_ref().is_none_or(ReflectionClass::is_abstract) {
        return Ok(());
    }
    if implements(class.as_ref(), TRANSLATABLE_INTERFACE)? {
        map_translatable(registry, metadata)?;
    }
    if implements(class.as_ref(), TRANSLATION_INTERFACE)? {
        map_translation(registry, metadata)?;
    }
    Ok(())
}

/// The model of a resource.
fn model(registry: &Registry, alias: &str) -> Result<String, Thrown> {
    registry.get(alias)?.class("model").ok_or_else(|| {
        Thrown::new(
            "InvalidArgumentException",
            format!("Class \"model\" is not configured for resource \"{alias}\"."),
            0,
        )
    })
}

/// Maps the translations of an entity.
fn map_translatable(registry: &Registry, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let Some(resource) = registry.by_class(&metadata.name) else {
        return Ok(());
    };
    if resource.parameter("translation").is_none() {
        return Ok(());
    }
    let target = model(registry, &format!("{}_translation", resource.alias()))?;
    if metadata.has_association("translations") {
        return Ok(());
    }
    metadata.map_one_to_many(php_array![
        "fieldName" => "translations",
        "targetEntity" => target,
        "mappedBy" => "translatable",
        "fetch" => FETCH_EXTRA_LAZY,
        "indexBy" => "locale",
        "cascade" => php_array!["persist", "remove"],
        "orphanRemoval" => true,
    ])
}

/// Maps a translation: its entity, its locale, and that an entity has
/// only one translation for a locale.
fn map_translation(registry: &Registry, metadata: &mut ClassMetadataInfo) -> Result<(), Thrown> {
    let Some(resource) = registry.by_class(&metadata.name) else {
        return Ok(());
    };
    let target = model(registry, &resource.alias().replace("_translation", ""))?;
    if !metadata.has_association("translatable") {
        metadata.map_many_to_one(php_array![
            "fieldName" => "translatable",
            "targetEntity" => target,
            "inversedBy" => "translations",
            "joinColumns" => php_array![php_array![
                "name" => "translatable_id",
                "referencedColumnName" => "id",
                "onDelete" => "CASCADE",
                "nullable" => false,
            ]],
        ])?;
    }
    if !metadata.has_field("locale") {
        metadata.map_field(php_array![
            "fieldName" => "locale",
            "type" => "string",
            "nullable" => false,
        ])?;
    }
    let columns = [
        metadata.get_single_association_join_column_name("translatable")?,
        "locale".to_owned(),
    ];
    let mut constraints = match metadata.table.get(&"uniqueConstraints".into()) {
        Some(Value::Array(constraints)) => constraints.clone(),
        _ => PhpArray::new(),
    };
    if constraints.values().any(|known| covers(known, &columns)) {
        return Ok(());
    }
    let name = format!("{}_uniq_trans", metadata.get_table_name()?);
    constraints.insert(
        name.as_str(),
        php_array!["columns" => PhpArray::list(columns.map(Value::from))].into(),
    );
    metadata.set_primary_table(&php_array!["uniqueConstraints" => constraints]);
    Ok(())
}

/// Whether the unique constraint `known` has no column outside
/// `columns`.
fn covers(known: &Value, columns: &[String]) -> bool {
    let Value::Array(known) = known else {
        return false;
    };
    matches!(known.get(&"columns".into()), Some(Value::Array(known)) if known
        .values()
        .all(|column| columns.contains(&text(column))))
}
