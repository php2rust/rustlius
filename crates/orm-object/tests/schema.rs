//! What a listener of `postGenerateSchemaTable` does with the table.
//!
//! Upstream: none

use std::sync::Arc;

use php_class::event::value_of;
use php_class::prelude::*;
use php2rs_doctrine_dbal::schema::Schema;
use php2rs_doctrine_orm::mapping::ClassMetadata;
use php2rs_doctrine_orm::tools::event::GenerateSchemaTableEventArgs;
use rstest::{fixture, rstest};

/// The arguments for the table `trees`, which has two columns.
#[fixture]
fn event() -> GenerateSchemaTableEventArgs {
    orm_object::declare();
    let mut schema = Schema::new(Vec::new(), Vec::new(), None, &[]).unwrap();
    let table = schema.create_table("trees").unwrap();
    for name in ["id", "parent"] {
        table.add_column(name, "integer", &PhpArray::new()).unwrap();
    }
    let class = ClassMetadata::new("App\\Tree", None, None);
    GenerateSchemaTableEventArgs::new(Arc::new(class), schema, "trees")
}

fn table(event: &GenerateSchemaTableEventArgs) -> Value {
    value_of(event).call("getClassTable", &[]).unwrap()
}

#[rstest]
fn a_foreign_key_goes_to_the_schema(event: GenerateSchemaTableEventArgs) {
    let columns = |name: &str| Value::from(PhpArray::list([name.into()]));
    let arguments = ["trees".into(), columns("parent"), columns("id")];
    let options = php_array!["onDelete" => "CASCADE"].into();
    let [target, local, foreign] = &arguments;
    table(&event)
        .call(
            "addForeignKeyConstraint",
            &[target, local, foreign, &options],
        )
        .unwrap();
    let keys = event.with_class_table(|table| table.get_foreign_keys().iter().count());
    assert_eq!(keys, Some(1));
}

#[rstest]
#[case::column("hasColumn", "parent", true)]
#[case::other_column("hasColumn", "title", false)]
#[case::index("hasIndex", "idx_parent", false)]
fn a_table_answers(
    event: GenerateSchemaTableEventArgs,
    #[case] method: &str,
    #[case] name: &str,
    #[case] expected: bool,
) {
    let answer = table(&event).call(method, &[&name.into()]).unwrap();
    assert_eq!(answer, expected.into());
}

#[rstest]
fn a_listener_can_create_a_table(event: GenerateSchemaTableEventArgs) {
    let schema = value_of(&event).call("getSchema", &[]).unwrap();
    let made = schema.call("createTable", &[&"leaves".into()]).unwrap();
    made.call("addColumn", &[&"id".into(), &"integer".into()])
        .unwrap();
    let has_column = event.with_schema(|schema| {
        let table = schema.get_table("leaves").unwrap();
        table.has_column("id")
    });
    assert!(has_column);
}
