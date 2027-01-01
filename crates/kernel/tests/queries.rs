//! Calls each method of each repository of the shop on the example data, and
//! compares the results with PHP (`oracle/record_queries.php`).

#![expect(
    clippy::expect_used,
    reason = "a call that cannot be read must stop the test"
)]

use std::fs;
use std::sync::Arc;

use php_class::{Outcome, Php as _, construct, php};
use php2rs_compatibility_tools::value::{PhpArray, Value, json};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::mapping::AbstractClassMetadataFactory as _;
use rstest::rstest;
use serde_json::{Map, Value as Json, json};
use symfony_dependency_injection::container_interface::InvalidBehavior;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_dependency_injection::service_object::initialize_lazy_object;
use symfony_dotenv::Globals;

use crate::common;

const MYSQL: &str = "mysql://root@127.0.0.1:3390/query_shop?serverVersion=8.4&charset=utf8mb4";
const POSTGRESQL: &str =
    "postgresql://shop:shop@127.0.0.1:3391/query_shop?serverVersion=16&charset=utf8";

/// The number of rows of a query builder that the recording has.
const ROWS: i64 = 30;

struct Shop {
    manager: Arc<dyn EntityManagerInterface>,
}

impl Shop {
    fn value(&self, json: &Json) -> Outcome {
        Ok(match json {
            Json::Null => Value::Null,
            Json::Bool(value) => (*value).into(),
            Json::Number(value) => match value.as_i64() {
                Some(value) => value.into(),
                None => value.as_f64().expect("a number").into(),
            },
            Json::String(text) => text.as_str().into(),
            Json::Array(list) => {
                let list = list.iter().map(|value| self.value(value));
                PhpArray::list(list.collect::<Outcome<Vec<_>>>()?).into()
            }
            Json::Object(shown) => {
                if let Some(date) = shown.get("date") {
                    return construct("DateTime", &[&self.value(date)?]);
                }
                if let Some(Json::Object(pairs)) = shown.get("map") {
                    let mut array = PhpArray::new();
                    for (key, value) in pairs {
                        array.insert(key.as_str(), self.value(value)?);
                    }
                    return Ok(array.into());
                }
                let class = shown["entity"].as_str().expect("the class of an entity");
                let id = match &shown["id"]["id"] {
                    Json::Null => &shown["id"]["hash"]["uuid"],
                    id => id,
                };
                let found = run_now(self.manager.find(class, self.value(id)?))?;
                Value::Object(found.expect("a known entity"))
            }
        })
    }

    fn show(&self, value: &Value) -> Outcome<Json> {
        let object = match value {
            Value::Array(array) => return self.show_array(array),
            Value::Object(object) => object,
            value => {
                let text =
                    json::encode(value, json::JSON_PRESERVE_ZERO_FRACTION, 512).expect("JSON");
                let text = text.json.expect("JSON");
                return Ok(serde_json::from_slice(text.as_bytes()).expect("JSON"));
            }
        };
        if value.is_a("DateTimeInterface") {
            return Ok(json!({"date": value.call("format", &[&"c".into()])?.text()?}));
        }
        if value.is_a(r"Symfony\Component\Uid\AbstractUid") {
            return Ok(json!({"uuid": value.text()?}));
        }
        if value.is_a(r"Doctrine\ORM\QueryBuilder") {
            return self.show_builder(value);
        }
        if value.is_a(r"Pagerfanta\Pagerfanta") {
            let page = value.call("getCurrentPageResults", &[])?;
            return Ok(json!({
                "paginator": self.show(&value.call("getNbResults", &[])?)?,
                "page": self.show(&page)?,
            }));
        }
        if !self
            .manager
            .get_metadata_factory()
            .is_transient(object.class())?
        {
            let class = self.manager.get_class_metadata(object.class())?;
            let class = class.read();
            let mut identifier = Map::new();
            for (name, value) in class.get_identifier_values(object)?.iter() {
                let name = String::from_utf8_lossy(&name.bytes()).into_owned();
                identifier.insert(name, self.show(value)?);
            }
            let identifier = if identifier.is_empty() {
                json!([])
            } else {
                identifier.into()
            };
            return Ok(json!({"entity": class.get_name(), "id": identifier}));
        }
        if value.is_a("Traversable") {
            let items = php::iterator_to_array(&[value])?;
            return self.show(&items);
        }
        Ok(json!({"object": object.class()}))
    }

    fn show_array(&self, array: &PhpArray) -> Outcome<Json> {
        if array.is_list() {
            let shown = array.values().map(|value| self.show(value));
            return Ok(Json::Array(shown.collect::<Outcome<_>>()?));
        }
        let mut pairs = Map::new();
        for (key, value) in array.iter() {
            let key = String::from_utf8_lossy(&key.bytes()).into_owned();
            pairs.insert(key, self.show(value)?);
        }
        Ok(json!({"map": pairs}))
    }

    fn show_builder(&self, builder: &Value) -> Outcome<Json> {
        let query = builder.call("getQuery", &[])?;
        let mut parameters = Map::new();
        let all = builder.call("getParameters", &[])?.call("toArray", &[])?;
        for parameter in all.as_array().expect("the parameters").values() {
            let name = parameter.call("getName", &[])?.text()?;
            parameters.insert(name, self.show(&parameter.call("getValue", &[])?)?);
        }
        let dql = query.call("getDQL", &[])?.text()?;
        let sql = query.call("getSQL", &[])?.text()?;
        query.call("setMaxResults", &[&ROWS.into()])?;
        Ok(json!({
            "dql": dql,
            "sql": sql,
            "parameters": parameters,
            "result": self.show(&query.call("getResult", &[])?)?,
        }))
    }

    /// The result of a call, or its error.
    fn run(&self, repository: &Value, case: &Json) -> (&'static str, Json) {
        let result = (|| {
            let arguments = case["arguments"].as_array().expect("the arguments");
            let arguments = arguments.iter().map(|value| self.value(value));
            let arguments = arguments.collect::<Outcome<Vec<_>>>()?;
            let arguments: Vec<&Value> = arguments.iter().collect();
            let method = case["method"].as_str().expect("a method");
            self.show(&repository.call(method, &arguments)?)
        })();
        match result {
            Ok(value) => ("value", value),
            Err(error) => (
                "error",
                json!([error.class, error.message.to_string_lossy()]),
            ),
        }
    }
}

/// Whether two answers of a query without `ORDER BY` have the same rows.
/// MySQL gives them in another order for a prepared statement than for the
/// text that PDO sends.
fn is_same_without_order(made: &Json, case: &Json) -> bool {
    let sorted = |call: &Json| {
        let mut rows: Vec<String> = call["value"]
            .as_array()
            .map(|rows| rows.iter().map(Json::to_string).collect())
            .unwrap_or_default();
        rows.sort();
        rows
    };
    case["repository"] == "sylius.repository.product_option"
        && case["method"] == "findByPhrase"
        && sorted(made) == sorted(case)
}

#[rstest]
#[case::mysql("mysql", MYSQL)]
#[case::postgresql("postgresql", POSTGRESQL)]
fn the_repositories_answer_as_in_php(#[case] platform: &str, #[case] url: &str) {
    let name = format!("queries_{platform}.json");
    let cases = fs::read(common::record().join(&name)).expect("the recording");
    let cases: Vec<Json> = serde_json::from_slice(&cases).expect("JSON");
    let mut globals = Globals::new();
    globals.env.insert("DATABASE_URL", url.into());
    globals.server.insert("DATABASE_URL", url.into());
    let kernel = common::kernel_with(globals);
    let shop = Shop {
        manager: common::entity_manager(&kernel),
    };
    let container = kernel.get_container().expect("the container");
    let mut made = Vec::new();
    for case in &cases {
        let id = case["repository"].as_str().expect("a service");
        let repository = container
            .get(id, InvalidBehavior::Exception)
            .expect("the repository")
            .expect("a service");
        let repository = initialize_lazy_object(&repository).expect("the real repository");
        let (key, result) = shop.run(&repository, case);
        let mut shown = case.clone();
        let fields = shown.as_object_mut().expect("a call");
        fields.remove("value");
        fields.remove("error");
        fields.insert(key.to_owned(), result);
        made.push(shown);
    }
    let text = serde_json::to_string_pretty(&made).expect("JSON");
    fs::write(common::path("SHOP_OUT", "/tmp/sylius/out").join(name), text).expect("the file");
    let different = made
        .iter()
        .zip(&cases)
        .filter(|(made, case)| made != case && !is_same_without_order(made, case));
    assert_eq!(
        different.count(),
        0,
        "of {} calls are not as in PHP",
        cases.len()
    );
}
