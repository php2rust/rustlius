//! Port of `Tree/Mapping/Driver/Xml.php` and `Tree/Mapping/Validator.php`.
//!
//! Upstream: gedmo/doctrine-extensions src/Tree/Mapping/Driver/Xml.php

use php_class::Outcome;
use php2rs_doctrine_orm::mapping::ClassMetadataInfo;
use php2rs_doctrine_orm::mapping::driver::XmlElement;

use crate::mapping::{Configurations, Mapping, extension, fields, invalid, is_integer, marked};

const NESTED: &str = "nested";

/// The types that the field of the root can have.
const ROOT_TYPES: [&str; 6] = ["integer", "smallint", "bigint", "string", "guid", "int"];

pub(crate) static CONFIGURATIONS: Configurations<Nested> = Configurations::new();

/// The fields of a nested set. A field without a name is not in the mapping.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Nested {
    /// Whether the entity says that it is a tree.
    is_tree: bool,
    pub left: String,
    pub right: String,
    pub parent: String,
    pub root: Option<String>,
    pub level: Option<String>,
}

impl Mapping for Nested {
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()> {
        let name = class.get_name();
        let tree = extension(element, "tree");
        if let Some(kind) = tree.as_ref().and_then(|tree| tree.attr("type")) {
            if kind != NESTED {
                return Err(invalid(format!("Tree type: {kind} is not available.")));
            }
            self.is_tree = true;
        }
        let numbers = [
            ("tree-left", "left"),
            ("tree-right", "right"),
            ("tree-level", "level"),
        ];
        for (tag, title) in numbers {
            for (field, _) in fields(element, tag) {
                if !is_integer(class, &field)? {
                    return Err(invalid(format!(
                        "Tree {title} field - [{field}] type is not valid and must be 'integer' \
                         in class - {name}"
                    )));
                }
                match title {
                    "left" => self.left = field,
                    "right" => self.right = field,
                    _ => self.level = Some(field),
                }
            }
        }
        for (field, _) in fields(element, "tree-root") {
            if !ROOT_TYPES.contains(&class.get_field_mapping(&field)?.r#type.as_str()) {
                return Err(invalid(format!(
                    "Tree root field - [{field}] type is not valid and must be any of the \
                     'integer' types or 'string' in class - {name}"
                )));
            }
            self.root = Some(field);
        }
        if let Some((field, _)) = marked(element, "many-to-one", "field", "tree-parent").pop() {
            self.parent = field;
        }
        if let Some((field, _)) = marked(element, "many-to-one", "field", "tree-root").pop() {
            self.root = Some(field);
        }
        if class.is_mapped_superclass || *self == Self::default() {
            return Ok(());
        }
        self.validate(class)
    }
}

impl Nested {
    fn validate(&self, class: &ClassMetadataInfo) -> Outcome<()> {
        let name = class.get_name();
        if !self.is_tree {
            return Err(invalid(format!("Cannot find Tree type for class: {name}")));
        }
        if class.get_identifier().len() > 1 {
            return Err(invalid(format!(
                "Tree does not support composite identifiers in class - {name}"
            )));
        }
        let fields = [
            ("ancestor", &self.parent),
            ("left", &self.left),
            ("right", &self.right),
        ];
        let missing = fields.iter().filter(|(_, field)| field.is_empty());
        let missing: Vec<&str> = missing.map(|(title, _)| *title).collect();
        if missing.is_empty() {
            return Ok(());
        }
        let missing = missing.join(", ");
        Err(invalid(format!(
            "Missing properties: {missing} in class - {name}"
        )))
    }
}
