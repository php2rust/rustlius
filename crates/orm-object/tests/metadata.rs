//! What a listener of `loadClassMetadata` does with the metadata of a class.
//!
//! Upstream: none

use php_class::prelude::*;
use rstest::{fixture, rstest};

const METADATA: &str = r"Doctrine\ORM\Mapping\ClassMetadata";
const MAPPING: &str = r"Doctrine\ORM\Mapping\";

/// The metadata of a class with two fields and three associations.
#[fixture]
fn metadata() -> Value {
    orm_object::declare();
    let class = construct(METADATA, &[&"App\\Tree".into()]).unwrap();
    let id = php_array!["fieldName" => "id", "type" => "integer", "id" => true];
    let slug = php_array!["fieldName" => "slug", "type" => "string", "length" => 255];
    let parent = php_array![
        "fieldName" => "parent",
        "targetEntity" => "App\\Tree",
        "inversedBy" => "children",
        "joinColumns" => PhpArray::list([Value::from(php_array![
            "name" => "idParent",
            "referencedColumnName" => "id",
        ])]),
    ];
    let children = php_array![
        "fieldName" => "children",
        "targetEntity" => "App\\Tree",
        "mappedBy" => "parent",
    ];
    let tags = php_array![
        "fieldName" => "tags",
        "targetEntity" => "App\\Tag",
        "joinTable" => Value::from(php_array!["name" => "tree_tags"]),
    ];
    for (method, mapping) in [
        ("mapField", id),
        ("mapField", slug),
        ("mapManyToOne", parent),
        ("mapOneToMany", children),
        ("mapManyToMany", tags),
    ] {
        class.call(method, &[&mapping.into()]).unwrap();
    }
    class
}

fn mapping(metadata: &Value, kind: &str, name: &str) -> Value {
    metadata.get(kind).unwrap().item(&name.into()).unwrap()
}

#[rstest]
#[case::changed_superclass("isMappedSuperclass", true.into())]
#[case::changed_repository("customRepositoryClassName", "App\\Trees".into())]
fn a_property_keeps_its_value(metadata: Value, #[case] name: &str, #[case] value: Value) {
    metadata.set(name, value.clone()).unwrap();
    assert!(same(&metadata.get(name).unwrap(), &value));
}

#[rstest]
fn a_change_of_a_field_mapping_is_in_the_metadata(metadata: Value) {
    let slug = mapping(&metadata, "fieldMappings", "slug");
    slug.set("length", 31).unwrap();
    let again = metadata.call("getFieldMapping", &[&"slug".into()]).unwrap();
    assert_eq!(again.get("length").unwrap(), 31.into());
}

#[rstest]
fn a_field_mapping_has_the_methods_of_an_array(metadata: Value) {
    let slug = mapping(&metadata, "fieldMappings", "slug");
    assert_eq!(slug.item(&"columnName".into()).unwrap(), "slug".into());
}

#[rstest]
fn a_change_in_the_join_table_is_in_the_metadata(metadata: Value) {
    let tags = mapping(&metadata, "associationMappings", "tags");
    let table = tags.get("joinTable").unwrap();
    table.set("name", "prefix_tree_tags").unwrap();
    let again = mapping(&metadata, "associationMappings", "tags");
    let name = again.get("joinTable").unwrap().get("name").unwrap();
    assert_eq!(name, "prefix_tree_tags".into());
}

#[rstest]
fn a_join_column_has_the_methods_of_an_array(metadata: Value) {
    let parent = mapping(&metadata, "associationMappings", "parent");
    let columns = parent.item(&"joinColumns".into()).unwrap();
    let name = columns.item(&0.into()).unwrap().item(&"name".into());
    assert_eq!(name.unwrap(), "idParent".into());
}

/// `ClassMetadata::MANY_TO_ONE`, `ONE_TO_MANY` and `MANY_TO_MANY`.
#[rstest]
#[case::many_to_one("parent", 2)]
#[case::one_to_many("children", 4)]
#[case::many_to_many("tags", 8)]
fn an_association_has_its_type(metadata: Value, #[case] name: &str, #[case] kind: i64) {
    let association = mapping(&metadata, "associationMappings", name);
    assert_eq!(association.item(&"type".into()).unwrap(), kind.into());
}

#[rstest]
#[case::association("parent", "AssociationMapping", true)]
#[case::owning_side("parent", "OwningSideMapping", true)]
#[case::not_inverse_side("parent", "InverseSideMapping", false)]
#[case::inverse_side("children", "InverseSideMapping", true)]
#[case::to_many("children", "ToManyInverseSideMapping", true)]
#[case::to_many_owning_side("tags", "ToManyOwningSideMapping", true)]
fn an_association_is_of_its_classes(
    metadata: Value,
    #[case] name: &str,
    #[case] class: &str,
    #[case] expected: bool,
) {
    let association = mapping(&metadata, "associationMappings", name);
    assert_eq!(association.is_a(&format!("{MAPPING}{class}")), expected);
}

#[rstest]
fn an_association_can_be_removed(metadata: Value) {
    metadata
        .unset_item("associationMappings", &"children".into())
        .unwrap();
    let names = metadata.call("getAssociationNames", &[]).unwrap();
    assert_eq!(
        names,
        PhpArray::list(["parent".into(), "tags".into()]).into()
    );
}

#[rstest]
fn an_association_can_go_to_another_class(metadata: Value) {
    let other = construct(METADATA, &[&"App\\Leaf".into()]).unwrap();
    let children = mapping(&metadata, "associationMappings", "children");
    other
        .assign_item("associationMappings", &[Some("children".into())], children)
        .unwrap();
    let names = other.call("getAssociationNames", &[]).unwrap();
    assert_eq!(names, PhpArray::list(["children".into()]).into());
}

#[rstest]
fn a_builder_adds_an_index(metadata: Value) {
    let builder = construct(
        r"Doctrine\ORM\Mapping\Builder\ClassMetadataBuilder",
        &[&metadata],
    )
    .unwrap();
    let columns = Value::from(PhpArray::list(["slug".into()]));
    builder
        .call("addIndex", &[&columns, &"idx_slug".into()])
        .unwrap();
    let index = metadata.get("table").unwrap().item(&"indexes".into());
    let index = index.unwrap().item(&"idx_slug".into()).unwrap();
    assert_eq!(index.item(&"columns".into()).unwrap(), columns);
}
