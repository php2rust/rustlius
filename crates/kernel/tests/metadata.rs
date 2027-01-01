//! Compares what the entity manager knows of each entity with PHP
//! (`oracle/record_metadata.php`).

use std::fs;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, json, php_array};
use php2rs_doctrine_orm::mapping::AssociationMapping;
use php2rs_doctrine_orm::mapping::class_metadata::{ClassMetadataInfo, sort_direction};
use php2rs_doctrine_orm::mapping::ordered_map::OrderedMap;
use php2rs_doctrine_orm::query::SortDirection;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use serde_json::Value as Json;
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_doctrine_bridge::form::values::ObjectManagerObject;

use crate::common;

#[test]
fn the_entities_have_the_metadata_of_php() {
    let kernel = common::kernel();
    let container = kernel.get_container().expect("the container");
    let manager = container
        .get("doctrine.orm.entity_manager", InvalidBehavior::Exception)
        .expect("the entity manager")
        .expect("a service");
    let manager = initialize_lazy_object(&manager).expect("the real entity manager");
    let manager = ObjectManagerObject::entity_manager_of(&manager).expect("an entity manager");
    let mut classes = Vec::new();
    for class in manager
        .get_metadata_factory()
        .get_all_metadata()
        .expect("the metadata")
    {
        let class = class.read();
        classes.push((class.name.clone(), describe(&class)));
    }
    classes.sort_by(|(a, _), (b, _)| a.cmp(b));
    let mut all = PhpArray::new();
    for (name, class) in classes {
        all.insert(name.as_str(), class.into());
    }
    let made = json::encode(&all.into(), 0, 512)
        .expect("JSON")
        .json
        .expect("JSON");
    let file = common::path("SHOP_OUT", "/tmp/sylius/out").join("metadata.json");
    fs::write(file, &made).expect("the file");
    let made: Json = serde_json::from_str(&made).expect("JSON");
    let recorded = fs::read(common::record().join("metadata.json")).expect("the recording");
    let recorded: Json = serde_json::from_slice(&recorded).expect("JSON");
    assert!(made == recorded, "run oracle/compare_metadata.py");
}

/// The same form as in the recorder.
fn describe(class: &ClassMetadataInfo) -> PhpArray {
    let mut fields = PhpArray::new();
    for (name, field) in class.field_mappings.iter() {
        fields.insert(name, without_empty(&field.to_array()).into());
    }
    let mut associations = PhpArray::new();
    for (name, association) in class.association_mappings.iter() {
        associations.insert(name, describe_association(association).into());
    }
    let discriminator = class.discriminator_column.as_ref();
    php_array![
        "root" => class.root_entity_name.as_str(),
        "repository" => text(class.custom_repository_class_name.as_deref()),
        "mappedSuperclass" => class.is_mapped_superclass,
        "embedded" => class.is_embedded_class,
        "readOnly" => class.is_read_only,
        "parents" => list(&class.parent_classes),
        "subclasses" => list(&class.sub_classes),
        "identifier" => list(&class.identifier),
        "inheritance" => class.inheritance_type,
        "generator" => class.generator_type,
        "idGenerator" => text(class.id_generator.as_ref().map(|generator| generator.class_name())),
        "sequence" => class.sequence_generator_definition.clone().map_or(Value::Null, Value::from),
        "table" => class.table.clone(),
        "discriminator" => discriminator.map_or(Value::Null, |column| {
            without_empty(&column.to_array()).into()
        }),
        "discriminatorMap" => class.discriminator_map.clone(),
        "discriminatorValue" => class.discriminator_value.clone(),
        "callbacks" => map(&class.lifecycle_callbacks, |methods: &Vec<String>| list(methods).into()),
        "listeners" => map(&class.entity_listeners, |listeners| {
            PhpArray::list(listeners.iter().map(|listener| {
                Value::from(php_array![
                    "class" => listener.class.as_str(),
                    "method" => listener.method.as_str(),
                ])
            }))
            .into()
        }),
        "tracking" => class.change_tracking_policy,
        "versioned" => class.is_versioned,
        "versionField" => text(class.version_field.as_deref()),
        "columns" => map(&class.column_names, |name| name.as_str().into()),
        "fieldNames" => map(&class.field_names, |name| name.as_str().into()),
        "fields" => fields,
        "associations" => associations,
    ]
}

fn describe_association(association: &AssociationMapping) -> PhpArray {
    let mut described = php_array!["class" => association.class_name()];
    let mapping = association.to_array().expect("the array of a mapping");
    for (key, value) in without_empty(&mapping).iter() {
        described.insert(key.clone(), value.clone());
    }
    if described.contains_key(&Key::from("joinColumns")) {
        let columns = association
            .join_columns
            .iter()
            .map(|column| Value::from(without_empty(&column.to_array())));
        described.insert("joinColumns", PhpArray::list(columns).into());
    }
    described
}

fn without_empty(mapping: &PhpArray) -> PhpArray {
    let mut full = PhpArray::new();
    for (key, value) in mapping.iter() {
        let is_empty = match value {
            Value::Null | Value::Bool(false) => true,
            Value::Array(array) => array.is_empty(),
            _ => false,
        };
        if !is_empty {
            full.insert(key.clone(), plain(value));
        }
    }
    full
}

/// An object is its class. The port has two things of a newer ORM than the
/// shop: directions as an enum and names of foreign keys.
fn plain(value: &Value) -> Value {
    match value {
        Value::Object(object) if object.class() == "SortDirection" => {
            let ascending = sort_direction(SortDirection::Ascending).identical(value);
            (if ascending { "ASC" } else { "DESC" }).into()
        }
        Value::Object(object) => object.class().into(),
        Value::Array(array) => {
            let mut all = PhpArray::new();
            for (key, value) in array.iter() {
                let name = key.to_value().to_php_string().unwrap_or_default();
                let is_newer = name
                    .to_string_lossy()
                    .to_lowercase()
                    .ends_with("foreignkeyname");
                if !(is_newer && value.is_null()) {
                    all.insert(key.clone(), plain(value));
                }
            }
            all.into()
        }
        value => value.clone(),
    }
}

fn text(text: Option<&str>) -> Value {
    text.map_or(Value::Null, Value::from)
}

fn list(names: &[String]) -> PhpArray {
    PhpArray::list(names.iter().map(|name| Value::from(name.as_str())))
}

fn map<V>(entries: &OrderedMap<V>, value: impl Fn(&V) -> Value) -> PhpArray {
    let mut array = PhpArray::new();
    for (name, entry) in entries.iter() {
        array.insert(name, value(entry));
    }
    array
}
