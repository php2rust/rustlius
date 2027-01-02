//! The metadata of an entity class.
//!
//! Upstream: doctrine/orm src/Mapping/ClassMetadata.php

use std::sync::Arc;

use php_class::reflection::{declared_property, reflection_class};
use php_class::{Outcome, Php as _, php, register_constructor};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Thrown, Value, ops};
use php2rs_doctrine_orm::mapping::class_metadata::CLASS;
use php2rs_doctrine_orm::mapping::{ClassMetadata, ClassMetadataInfo};

use crate::arguments::{array, object, optional_array, optional_text, text, value};
use crate::{configuration, mapping};

#[derive(Debug)]
struct MetadataObject(Arc<ClassMetadata>);

/// The metadata as a PHP value.
pub fn object_of(class: Arc<ClassMetadata>) -> Value {
    Value::new_object(MetadataObject(class))
}

/// The metadata of a PHP value.
pub fn metadata_of(value: &Value) -> Outcome<Arc<ClassMetadata>> {
    value
        .as_object()
        .and_then(|object| object.downcast_ref::<MetadataObject>())
        .map(|object| Arc::clone(&object.0))
        .ok_or_else(|| {
            let message = format!("This is not class metadata, but {}", value.debug_type());
            Thrown::new("TypeError", message, 0)
        })
}

/// The properties whose values are mapping objects.
const MAPPINGS: [&str; 3] = ["fieldMappings", "associationMappings", "embeddedClasses"];

pub(crate) fn declare() {
    register_constructor(CLASS, |arguments| {
        let name = arguments
            .first()
            .map_or_else(|| Ok(String::new()), |name| name.text())?;
        let strategy = match arguments.get(1) {
            None | Some(Value::Null) => None,
            Some(strategy) => Some(configuration::naming_strategy_of(strategy)?),
        };
        let class = ClassMetadataInfo::new(name, strategy, None);
        Ok(object_of(Arc::new(ClassMetadata::from_info(class))))
    });
}

fn list(names: impl IntoIterator<Item = String>) -> Value {
    PhpArray::list(names.into_iter().map(|name| Value::from(name.as_str()))).into()
}

impl MetadataObject {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let class = self.0.read();
        Ok(Some(match name {
            "getname" => class.name.as_str().into(),
            "gettablename" => class.get_table_name()?.as_str().into(),
            "getfieldnames" => list(class.get_field_names()),
            "getassociationnames" => list(class.get_association_names()),
            "getidentifier" | "getidentifierfieldnames" => list(class.identifier.clone()),
            "getsingleidentifierfieldname" => {
                class.get_single_identifier_field_name()?.as_str().into()
            }
            "isidentifier" => class.is_identifier(&text(arguments, 0)?).into(),
            "hasfield" => class.has_field(&text(arguments, 0)?).into(),
            "hasassociation" => class.has_association(&text(arguments, 0)?).into(),
            "issinglevaluedassociation" => class
                .is_single_valued_association(&text(arguments, 0)?)
                .into(),
            "iscollectionvaluedassociation" => class
                .is_collection_valued_association(&text(arguments, 0)?)
                .into(),
            "getassociationtargetclass" => class
                .get_association_target_class(&text(arguments, 0)?)?
                .as_str()
                .into(),
            "gettypeoffield" => class
                .get_type_of_field(&text(arguments, 0)?)
                .map_or(Value::Null, |kind| kind.as_str().into()),
            "getcolumnname" => class.get_column_name(&text(arguments, 0)?).as_str().into(),
            "getidentifiervalues" => class
                .get_identifier_values(&object(arguments, 0, "getIdentifierValues")?)?
                .into(),
            "getfieldvalue" => class.get_field_value(
                &object(arguments, 0, "getFieldValue")?,
                &text(arguments, 1)?,
            )?,
            "setfieldvalue" => {
                let entity = object(arguments, 0, "setFieldValue")?;
                class.set_field_value(&entity, &text(arguments, 1)?, value(arguments, 2))?;
                Value::Null
            }
            "getcolumnnames" => list(match optional_array(arguments, 0) {
                Some(names) => class.get_column_names(Some(&texts(&names.into())?)),
                None => class.get_column_names(None),
            }),
            "getidentifiercolumnnames" => list(class.get_identifier_column_names()),
            "getsingleidentifiercolumnname" => class.get_single_identifier_column_name()?.into(),
            "getfieldname" => class.get_field_name(&text(arguments, 0)?).into(),
            "getfieldforcolumn" => class.get_field_for_column(&text(arguments, 0)?)?.into(),
            "getschemaname" => class.get_schema_name().map_or(Value::Null, Value::from),
            "getassociationmappedbytargetfield" => class
                .get_association_mapped_by_target_field(&text(arguments, 0)?)?
                .into(),
            "getlifecyclecallbacks" => list(class.get_lifecycle_callbacks(&text(arguments, 0)?)),
            "getfieldmapping" | "getassociationmapping" => {
                let field = text(arguments, 0)?;
                let property = if name == "getfieldmapping" {
                    class.get_field_mapping(&field)?;
                    "fieldMappings"
                } else {
                    class.get_association_mapping(&field)?;
                    "associationMappings"
                };
                drop(class);
                self.mappings(property).item(&field.into())?
            }
            "getassociationmappings" => {
                drop(class);
                self.mappings("associationMappings")
            }
            "getreflectionclass" => reflection_class(&class.name).unwrap_or_default(),
            "getreflectionproperty" => declared_property(&class.name, &text(arguments, 0)?)?,
            "getsingleidreflectionproperty" => {
                let field = class.get_single_identifier_field_name()?;
                declared_property(&class.name, &field)?
            }
            _ => {
                if let Some(answer) = is(&class, name, arguments)? {
                    return Ok(Some(answer.into()));
                }
                drop(class);
                let mut class = self.0.write();
                if !map(&mut class, name, arguments)? && !change(&mut class, name, arguments)? {
                    return Ok(None);
                }
                Value::Null
            }
        }))
    }

    /// The mappings as objects that change the metadata.
    fn mappings(&self, property: &str) -> Value {
        let mappings = self.0.read().property_value(property);
        match mappings {
            Some(Value::Array(mappings)) => mapping::objects_of(&self.0, property, &mappings),
            _ => PhpArray::new().into(),
        }
    }
}

fn texts(values: &Value) -> Outcome<Vec<String>> {
    php::values(values)?.iter().map(Value::text).collect()
}

/// The questions about the class or one of its fields.
fn is(class: &ClassMetadataInfo, name: &str, arguments: &[Value]) -> Outcome<Option<bool>> {
    let field = || text(arguments, 0);
    Ok(Some(match name {
        "isnullable" => class.is_nullable(&field()?)?,
        "isuniquefield" => class.is_unique_field(&field()?)?,
        "isindexed" => class.is_indexed(&field()?)?,
        "isinheritedfield" => class.is_inherited_field(&field()?),
        "isinheritedassociation" => class.is_inherited_association(&field()?),
        "isassociationinverseside" => class.is_association_inverse_side(&field()?),
        "haslifecyclecallbacks" => class.has_lifecycle_callbacks(&field()?),
        "isrootentity" => class.is_root_entity(),
        "isinheritancetypenone" => class.is_inheritance_type_none(),
        "isinheritancetypejoined" => class.is_inheritance_type_joined(),
        "isinheritancetypesingletable" => class.is_inheritance_type_single_table(),
        "isidgeneratoridentity" => class.is_id_generator_identity(),
        "isidgeneratorsequence" => class.is_id_generator_sequence(),
        "isidentifiernatural" => class.is_identifier_natural(),
        _ => return Ok(None),
    }))
}

/// The methods that add a field or an association. Gives whether `name` is
/// one of them.
fn map(class: &mut ClassMetadataInfo, name: &str, arguments: &[Value]) -> Outcome<bool> {
    let mapping = || array(arguments, 0);
    match name {
        "mapfield" => class.map_field(mapping()),
        "mapembedded" => class.map_embedded(mapping()),
        "maponetomany" => class.map_one_to_many(mapping()),
        "mapmanytoone" => class.map_many_to_one(mapping()),
        "mapmanytomany" => class.map_many_to_many(mapping()),
        "maponetoone" => class.map_one_to_one(mapping()),
        "setassociationoverride" => {
            class.set_association_override(&text(arguments, 0)?, &array(arguments, 1))
        }
        "setattributeoverride" => {
            class.set_attribute_override(&text(arguments, 0)?, &array(arguments, 1))
        }
        _ => return Ok(false),
    }?;
    Ok(true)
}

/// The other methods that change the metadata. Gives whether `name` is one
/// of them.
fn change(class: &mut ClassMetadataInfo, name: &str, arguments: &[Value]) -> Outcome<bool> {
    let number = || ops::to_int(&value(arguments, 0));
    match name {
        "setcustomrepositoryclass" => {
            class.set_custom_repository_class(optional_text(arguments, 0)?.as_deref());
        }
        "initializereflection" => {
            let service = configuration::reflection_service_of(&value(arguments, 0))?;
            class.initialize_reflection(service.as_ref())?;
        }
        "setprimarytable" => class.set_primary_table(&array(arguments, 0)),
        "settablename" => class.set_table_name(&text(arguments, 0)?),
        "setidgeneratortype" => class.set_id_generator_type(number()),
        "setidgenerator" => class.set_property_value("idGenerator", &value(arguments, 0))?,
        "setinheritancetype" => class.set_inheritance_type(number())?,
        "setchangetrackingpolicy" => class.set_change_tracking_policy(number()),
        "setdiscriminatorcolumn" => {
            class.set_discriminator_column(optional_array(arguments, 0))?;
        }
        "setdiscriminatormap" => class.set_discriminator_map(&array(arguments, 0))?,
        "adddiscriminatormapclass" => class
            .add_discriminator_map_class(&php::key(&value(arguments, 0))?, &text(arguments, 1)?)?,
        "setsubclasses" => class.set_subclasses(&texts(&value(arguments, 0))?),
        "setparentclasses" => class.set_parent_classes(texts(&value(arguments, 0))?),
        "addlifecyclecallback" => {
            class.add_lifecycle_callback(&text(arguments, 0)?, &text(arguments, 1)?)?;
        }
        "addentitylistener" => class.add_entity_listener(
            &text(arguments, 0)?,
            &text(arguments, 1)?,
            &text(arguments, 2)?,
        )?,
        "setversioned" => class.set_versioned(value(arguments, 0).is_truthy()),
        "setversionfield" => class.set_version_field(optional_text(arguments, 0)?),
        "markreadonly" => class.mark_read_only(),
        _ => return Ok(false),
    }
    Ok(true)
}

impl PhpObject for MetadataObject {
    fn class(&self) -> &str {
        CLASS
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class.eq_ignore_ascii_case(CLASS)
            || class.eq_ignore_ascii_case("Doctrine\\Persistence\\Mapping\\ClassMetadata")
    }

    fn property(&self, name: &[u8]) -> Option<Value> {
        let name = std::str::from_utf8(name).ok()?;
        if MAPPINGS.contains(&name) {
            return Some(self.mappings(name));
        }
        self.0.read().property_value(name)
    }

    fn set_property(&self, name: &[u8], value: Value) -> Option<Outcome<()>> {
        let name = std::str::from_utf8(name).ok()?;
        let value = mapping::plain(&value);
        Some(self.0.write().set_property_value(name, &value))
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

/// The name of the class of a PHP value that holds metadata.
pub(crate) fn name_of(value: &Value) -> Outcome<String> {
    value.call("getName", &[])?.text()
}
