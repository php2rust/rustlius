//! Compares the SQL that creates the tables with PHP
//! (`oracle/record_schema.php`).

use std::fs;

use php2rs_doctrine_orm::tools::SchemaTool;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use rstest::rstest;
use symfony_dotenv::Globals;

use crate::common;

const MYSQL: &str = "mysql://root@127.0.0.1:3390/sylius?serverVersion=8.4&charset=utf8mb4";
const POSTGRESQL: &str = "postgresql://shop:shop@127.0.0.1:3391/shop?serverVersion=16&charset=utf8";

#[rstest]
#[case::mysql("mysql", MYSQL)]
#[case::postgresql("postgresql", POSTGRESQL)]
fn the_tables_are_those_of_php(#[case] platform: &str, #[case] url: &str) {
    let mut globals = Globals::new();
    globals.env.insert("DATABASE_URL", url.into());
    globals.server.insert("DATABASE_URL", url.into());
    let kernel = common::kernel_with(globals);
    let manager = common::entity_manager(&kernel);
    let classes = manager
        .get_metadata_factory()
        .get_all_metadata()
        .expect("the metadata");
    let sql = SchemaTool::new(&manager)
        .get_create_schema_sql(&classes)
        .expect("the SQL");
    let made = format!("{};\n", sql.join(";\n"));
    let name = format!("schema_{platform}.sql");
    let out = common::path("SHOP_OUT", "/tmp/sylius/out").join(&name);
    fs::write(out, &made).expect("the file");
    let recorded = fs::read_to_string(common::record().join(&name)).expect("the recording");
    assert!(
        statements(&made) == statements(&recorded),
        "compare the two files {name}"
    );
}

/// The statements without an order. PHP reads the mapping files in the
/// order of the disk, and the port has a newer ORM, which adds the indexes
/// of the foreign keys last.
fn statements(sql: &str) -> Vec<Vec<&str>> {
    let mut all: Vec<Vec<&str>> = sql
        .lines()
        .map(|statement| {
            let mut parts: Vec<&str> = statement.split(", ").collect();
            parts.sort_unstable();
            parts
        })
        .collect();
    all.sort_unstable();
    all
}
