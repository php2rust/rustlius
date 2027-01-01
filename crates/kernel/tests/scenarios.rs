//! Runs the scenarios with the entity manager of the shop and compares the
//! database and the entities with PHP (`oracle/run_scenarios.php`).

#![expect(
    clippy::expect_used,
    reason = "a scenario that cannot be read must stop the test"
)]

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Write as _};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Once};

use php_class::{Class, Outcome, Php as _, construct, php, same};
use php2rs_compatibility_tools::value::{
    Handle, Object, PhpArray, Thrown, Value, date_create, json,
};
use php2rs_doctrine_dbal::{Connection, ParameterTypes};
use php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface;
use php2rs_doctrine_orm::persistent_collection::PersistentCollection;
use php2rs_doctrine_orm::run_now::run_now;
use php2rs_doctrine_persistence::php_reflection::class_info;
use rstest::rstest;
use serde_json::{Map, Value as Json, json};
use shop_kernel::kernel::ShopKernel;
use symfony_dependency_injection::exception::to_thrown;
use symfony_dependency_injection::kernel::KernelInterface as _;
use symfony_dotenv::Globals;
use symfony_framework_bundle::kernel::MicroAppKernel;
use symfony_http_foundation::request::{Content, Create, Request};
use symfony_http_foundation::request_object::RequestObject;
use symfony_objects::session::{MOCK_STORAGE, SESSION};

use crate::common;

const MYSQL: &str = "mysql://root@127.0.0.1:3390/SCHEMA?serverVersion=8.4&charset=utf8mb4";
const POSTGRESQL: &str =
    "postgresql://shop:shop@127.0.0.1:3391/SCHEMA?serverVersion=16&charset=utf8";

/// The kernel, its entity manager and its mail recorder.
type Started = (
    Arc<MicroAppKernel<ShopKernel>>,
    Arc<dyn EntityManagerInterface>,
    Value,
);

/// The entities of one scenario by their names.
struct Scenario<'a> {
    kernel: &'a MicroAppKernel<ShopKernel>,
    manager: &'a Arc<dyn EntityManagerInterface>,
    /// The folder of the scenarios.
    folder: &'a Path,
    objects: Vec<(String, Value)>,
    log: Vec<Json>,
}

impl Scenario<'_> {
    fn value(&self, json: &Json) -> Outcome {
        Ok(match json {
            Json::Null => Value::Null,
            Json::Bool(value) => (*value).into(),
            Json::Number(value) => match value.as_i64() {
                Some(value) => value.into(),
                None => value.as_f64().expect("a number").into(),
            },
            Json::String(text) => match text.split_once(':') {
                Some(("date", date)) => construct("DateTime", &[&date.into()])?,
                Some(("immutable", date)) => construct("DateTimeImmutable", &[&date.into()])?,
                _ => text
                    .strip_prefix('@')
                    .map_or_else(|| text.as_str().into(), |name| self.named(name)),
            },
            Json::Array(list) => {
                let mut array = PhpArray::new();
                for value in list {
                    array.push(self.value(value)?).ok();
                }
                array.into()
            }
            Json::Object(pairs) => {
                let mut array = PhpArray::new();
                for (key, value) in pairs {
                    array.insert(key.as_str(), self.value(value)?);
                }
                array.into()
            }
        })
    }

    fn named(&self, name: &str) -> Value {
        let found = self.objects.iter().find(|(known, _)| known == name);
        found.expect("a known name").1.clone()
    }

    fn object(&self, name: &str) -> Object {
        Arc::clone(self.named(name).as_object().expect("an object"))
    }

    fn keep(&mut self, name: &str, value: Value) {
        match self.objects.iter_mut().find(|(known, _)| known == name) {
            Some(known) => known.1 = value,
            None => self.objects.push((name.to_owned(), value)),
        }
    }

    fn show(&self, value: &Value) -> Outcome<Json> {
        Ok(match value {
            Value::Array(array) => show_array(array, |value| self.show(value))?,
            Value::Object(object) if value.is_a("DateTimeInterface") => {
                let text = value.call("format", &[&"Y-m-d H:i:s".into()])?.text()?;
                if let Some(now) = recent(&text) {
                    now
                } else {
                    debug_assert!(object.class().starts_with("DateTime"), "a date");
                    json!(value.call("format", &[&"c".into()])?.text()?)
                }
            }
            Value::Object(object) => {
                let collection = object.downcast_ref::<PersistentCollection>();
                if collection.is_some_and(|collection| !collection.is_initialized()) {
                    return Ok(json!("not loaded"));
                }
                if value.is_a(r"Doctrine\Common\Collections\Collection") {
                    return self.show(&value.call("toArray", &[])?);
                }
                if value.is_a("IteratorAggregate") {
                    let values = value.call("getIterator", &[])?;
                    return self.show(&php::iterator_to_array(&[&values])?);
                }
                let known = self.objects.iter().find(|(_, known)| same(known, value));
                json!(
                    known.map_or_else(|| object.class().to_owned(), |(name, _)| format!("@{name}"))
                )
            }
            value => scalar(value),
        })
    }

    fn run(&mut self, step: &Json) -> Outcome<()> {
        let step = step.as_array().expect("a step");
        let what = step[0].as_str().expect("the kind of the step");
        let name = step.get(1).and_then(Json::as_str).unwrap_or_default();
        let rest = step.iter().skip(2).map(|value| self.value(value));
        let rest = rest.collect::<Outcome<Vec<_>>>()?;
        let arguments: Vec<&Value> = rest.iter().skip(1).collect();
        let first = || rest[0].text();
        match what {
            // The steps of another file.
            "include" => {
                for step in &steps_of(&self.folder.join(name)) {
                    self.run(step)?;
                }
            }
            "service" => {
                let service = common::service(self.kernel, &first()?);
                self.keep(name, service.map_err(to_thrown)?);
            }
            // What a method gives, under a new name.
            "keep" => {
                let made = self
                    .named(&first()?)
                    .call(&rest[1].text()?, &arguments[1..])?;
                self.keep(name, made);
            }
            // A private property: the service that an object got.
            "part" => {
                let made = rest[0].get(&rest[1].text()?)?;
                self.keep(name, made);
            }
            // The current request, with a session in "NAME_session".
            "request" => self.request(name, &rest[0])?,
            "new" => self.keep(name, construct(&first()?, &arguments)?),
            "call" => {
                self.named(name).call(&first()?, &arguments)?;
            }
            "set" => {
                let object = self.object(name);
                let class = self.manager.get_class_metadata(object.class())?;
                let class = class.read();
                class.set_field_value(&object, &first()?, rest[1].clone())?;
            }
            "show" => {
                let method = first()?;
                let value = self.named(name).call(&method, &arguments)?;
                self.log.push(json!([name, method, self.show(&value)?]));
            }
            "persist" => self.manager.persist(&self.object(name))?,
            "remove" => run_now(self.manager.remove(&self.object(name)))?,
            "refresh" => run_now(self.manager.refresh(&self.object(name)))?,
            "find" => {
                let Value::Array(criteria) = &rest[1] else {
                    panic!("criteria")
                };
                let repository = self.manager.get_repository(&first()?)?;
                let found = run_now(repository.find_one_by(criteria, None))?;
                self.keep(name, found.map_or(Value::Null, Value::Object));
            }
            "flush" => run_now(self.manager.flush())?,
            "clear" => self.manager.clear()?,
            "getters" => {
                let values = self.getters(&self.named(name));
                self.log.push(json!([name, what, values]));
            }
            "violations" => {
                let groups = rest.first().cloned().unwrap_or_default();
                let found = self
                    .violations(&self.named(name), &groups)
                    .unwrap_or_else(|thrown| error_of(&thrown));
                self.log.push(json!([name, what, found]));
            }
            // What a method gives, or its error.
            "try" => {
                let method = first()?;
                let value = self.attempt(self.named(name).call(&method, &arguments));
                self.log.push(json!([name, method, value]));
            }
            _ => panic!("no step {what}"),
        }
        Ok(())
    }

    fn request(&mut self, name: &str, options: &Value) -> Outcome<()> {
        let option = |name: &str| options.as_array().and_then(|all| all.get(&name.into()));
        let array = |name: &str| option(name).and_then(Value::as_array).cloned();
        let text = |name: &str| option(name).and_then(Value::to_php_string);
        let uri = text("uri").expect("the address");
        let create = Create {
            method: text("method"),
            parameters: array("parameters").unwrap_or_default(),
            server: array("server").unwrap_or_default(),
            content: text("content").map_or_else(Content::default, Content::String),
            ..Create::default()
        };
        let request = Request::create_with(uri.as_bytes(), create).expect("a request");
        let request = RequestObject::value(Handle::new(request));
        let attributes = Value::Array(array("attributes").unwrap_or_default());
        request.get("attributes")?.call("add", &[&attributes])?;
        let storage = construct(MOCK_STORAGE, &[])?;
        let session = construct(SESSION, &[&storage])?;
        request.call("setSession", &[&session])?;
        let requests = common::service(self.kernel, "request_stack").map_err(to_thrown)?;
        requests.call("push", &[&request])?;
        self.keep(name, request);
        self.keep(&format!("{name}_session"), session);
        Ok(())
    }

    fn attempt(&self, result: Outcome) -> Json {
        result
            .and_then(|value| self.show(&value))
            .unwrap_or_else(|thrown| error_of(&thrown))
    }

    /// What each public method without arguments says about an object.
    fn getters(&self, object: &Value) -> Json {
        let is_getter = |name: &str| {
            ["get", "is", "has"].iter().any(|start| {
                name.strip_prefix(start)
                    .is_some_and(|rest| rest.starts_with(|first: char| first.is_ascii_uppercase()))
            })
        };
        let mut names = BTreeSet::new();
        let mut class = Some(object.as_object().expect("an object").class().to_owned());
        while let Some(info) = class.as_deref().and_then(class_info) {
            let methods = info.methods().iter().filter(|method| method.is_public());
            names.extend(
                methods
                    .map(|method| method.name().to_owned())
                    .filter(|name| is_getter(name)),
            );
            class = info.parent().map(str::to_owned);
        }
        let values = names.into_iter().filter_map(|name| {
            let result = object.call(&name, &[]);
            // A method with arguments.
            let is_skipped = matches!(&result, Err(thrown) if thrown.class == "ArgumentCountError");
            (!is_skipped).then(|| json!([name, self.attempt(result)]))
        });
        Json::Array(values.collect())
    }

    /// The errors that the validator finds in an object.
    fn violations(&self, object: &Value, groups: &Value) -> Outcome<Json> {
        let validator = common::service(self.kernel, "validator").map_err(to_thrown)?;
        let found = validator.call("validate", &[object, &Value::Null, groups])?;
        let mut shown = Vec::new();
        for (_, violation) in found.pairs()? {
            let part = |method: &str| self.show(&violation.call(method, &[])?);
            shown.push(json!([
                part("getPropertyPath")?,
                part("getMessageTemplate")?,
                part("getParameters")?,
                part("getCode")?
            ]));
        }
        Ok(Json::Array(shown))
    }

    fn entities(&self) -> Outcome<Json> {
        let mut entities = Map::new();
        for (name, value) in &self.objects {
            // A name with a dollar sign is not one of an entity.
            let Some(object) = value.as_object().filter(|_| !name.starts_with('$')) else {
                continue;
            };
            let class = self.manager.get_class_metadata(object.class())?;
            let class = class.read();
            let mut fields = Map::new();
            for field in class
                .get_field_names()
                .into_iter()
                .chain(class.get_association_names())
            {
                let value = class.get_field_value(object, &field)?;
                fields.insert(field, self.show(&value)?);
            }
            entities.insert(name.clone(), fields.into());
        }
        Ok(entities.into())
    }
}

/// A list or an object, as `json_encode()` chooses.
fn show_array(array: &PhpArray, show: impl Fn(&Value) -> Outcome<Json>) -> Outcome<Json> {
    if array.is_list() {
        return Ok(Json::Array(
            array.values().map(show).collect::<Outcome<_>>()?,
        ));
    }
    let pairs = array.iter().map(|(key, value)| {
        Ok((
            String::from_utf8_lossy(&key.bytes()).into_owned(),
            show(value)?,
        ))
    });
    Ok(Json::Object(pairs.collect::<Outcome<_>>()?))
}

/// "now" for a date and time of the last day.
fn recent(text: &str) -> Option<Json> {
    if text.len() != 19 || text.as_bytes()[10] != b' ' || text.as_bytes()[13] != b':' {
        return None;
    }
    let seconds = |text: &str| -> Option<i64> {
        let date = date_create::date_create(text.as_bytes(), None).ok()?.ok()?;
        date.format("U").parse().ok()
    };
    ((seconds("now")? - seconds(text)?).abs() < 86400).then(|| json!("now"))
}

/// The length of each encrypted value in the place of the value.
fn without_secrets(text: &str) -> String {
    const SUFFIX: &str = "#ENCRYPTED";
    let is_base64 =
        |character: char| character.is_ascii_alphanumeric() || "-_=".contains(character);
    let mut parts = text.split(SUFFIX).peekable();
    let mut shown = String::new();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            shown.push_str(part);
            break;
        }
        let start = part.trim_end_matches(is_base64);
        let length = part.len() - start.len() + SUFFIX.len();
        let _ = write!(shown, "{start}{length} encrypted characters");
    }
    shown
}

/// The length of each random token in the place of the token.
fn without_tokens(text: &str) -> String {
    let is_token = |character: char| character.is_ascii_alphanumeric() || "_~-".contains(character);
    let mut shown = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(is_token) {
        let (before, token) = rest.split_at(start);
        let end = token.find(|character| !is_token(character));
        let (token, after) = token.split_at(end.unwrap_or(token.len()));
        shown.push_str(before);
        shown.push_str(if token.len() == 64 {
            "64 random characters"
        } else {
            token
        });
        rest = after;
    }
    shown + rest
}

/// The code of a coupon without its random part: `PRE-******-END`.
fn without_coupon(text: &str) -> Option<Json> {
    let code = text.strip_prefix("PRE-")?.strip_suffix("-END")?;
    let is_code = code.bytes().all(|byte| byte.is_ascii_hexdigit());
    is_code.then(|| json!(format!("PRE-{}-END", "*".repeat(code.len()))))
}

/// Whether `text` is a UUID.
fn is_uuid(text: &str) -> bool {
    let lengths = text.split('-').map(str::len);
    lengths.eq([8, 4, 4, 4, 12])
        && text
            .bytes()
            .all(|byte| byte == b'-' || byte.is_ascii_hexdigit())
}

/// The part of a text that is not random.
fn without_random(text: &str) -> Option<Json> {
    let is_random = |byte: u8| byte.is_ascii_alphanumeric() || b"_~-".contains(&byte);
    if [43, 64].contains(&text.len()) && text.bytes().all(is_random) {
        return Some(json!(format!("{} random characters", text.len())));
    }
    if is_uuid(text) {
        return Some(json!("UUID"));
    }
    // `$argon2i$v=19$m=65536,t=4,p=1$` and the salt.
    let mut ends = text.match_indices('$').skip(3);
    let (end, _) = ends.next()?;
    let parameters = text[..end].rfind('$')?;
    text.starts_with("$argon2")
        .then(|| json!(text[..=parameters]))
}

fn scalar(value: &Value) -> Json {
    if let Value::String(text) = value {
        return std::str::from_utf8(text.as_bytes()).map_or_else(
            |_| {
                if text.as_bytes().len() == 16 {
                    return json!("UUID");
                }
                let hex = text.as_bytes().iter().map(|byte| format!("{byte:02x}"));
                json!(hex.collect::<String>())
            },
            |text| {
                let text = &without_tokens(&without_secrets(text));
                recent(text)
                    .or_else(|| without_random(text))
                    .or_else(|| without_coupon(text))
                    .unwrap_or_else(|| json!(text))
            },
        );
    }
    let text = json::encode(value, json::JSON_PRESERVE_ZERO_FRACTION, 512).expect("JSON");
    serde_json::from_slice(text.json.expect("JSON").as_bytes()).expect("JSON")
}

/// The answer of the database, which must not refuse the query.
fn answer<T, E: Debug>(query: impl Future<Output = Result<T, E>>) -> T {
    run_now(async { Ok(query.await.expect("the query")) }).expect("the answer")
}

fn execute(connection: &Connection, sql: &str) {
    answer(connection.execute_statement(sql, &PhpArray::new(), &ParameterTypes::new()));
}

/// The names of the tables, with a statement that makes them empty.
fn empty_tables(connection: &Connection, platform: &str) -> Vec<String> {
    let none = (PhpArray::new(), ParameterTypes::new());
    let schema = "SELECT table_name FROM information_schema.tables WHERE table_schema = ";
    let schema = if platform == "mysql" {
        format!("{schema}DATABASE()")
    } else {
        format!("{schema}'public'")
    };
    let tables = answer(connection.fetch_first_column(&schema, &none.0, &none.1))
        .iter()
        .map(|table| table.text().expect("a name"))
        .collect::<Vec<_>>();
    if platform == "mysql" {
        execute(connection, "SET FOREIGN_KEY_CHECKS = 0");
        for table in &tables {
            execute(connection, &format!("TRUNCATE TABLE {table}"));
        }
        execute(connection, "SET FOREIGN_KEY_CHECKS = 1");
    } else {
        let all = tables.join(", ");
        execute(
            connection,
            &format!("TRUNCATE TABLE {all} RESTART IDENTITY CASCADE"),
        );
    }
    tables
}

/// All rows of the tables that are not empty.
fn rows(connection: &Connection, tables: &[String]) -> Json {
    let none = (PhpArray::new(), ParameterTypes::new());
    let mut all = Map::new();
    for table in tables {
        let query = format!("SELECT * FROM {table}");
        let found = answer(connection.fetch_all_associative(&query, &none.0, &none.1));
        let found = found
            .iter()
            .map(|row| show_array(row, |value| Ok(scalar(value))).expect("a row"))
            .collect::<Vec<_>>();
        if !found.is_empty() {
            all.insert(table.clone(), found.into());
        }
    }
    all.into()
}

fn error_of(thrown: &Thrown) -> Json {
    let message = thrown.message.to_string_lossy();
    // The name of the database is not part of the result.
    let message = message.replace(&format!("{}.", database()), "");
    json!([thrown.class, without_tokens(&message)])
}

fn steps_of(file: &Path) -> Vec<Json> {
    serde_json::from_slice(&fs::read(file).expect("the scenario")).expect("the steps")
}

fn run((kernel, manager, mails): &Started, platform: &str, file: &Path) -> Json {
    let steps = steps_of(file);
    let connection = manager.get_connection();
    let tables = empty_tables(connection, platform);
    let set = mails.set("mails", Value::Array(PhpArray::new()));
    set.expect("the property");
    let mut scenario = Scenario {
        kernel,
        manager,
        folder: file.parent().expect("a folder"),
        objects: Vec::new(),
        log: Vec::new(),
    };
    let error = steps.iter().try_for_each(|step| scenario.run(step)).err();
    let error = error.map(|error| {
        // The name of the database is not part of the result.
        let message = error
            .message
            .to_string_lossy()
            .replace(&format!("`{}`.", database()), "");
        json!([error.class, message])
    });
    json!({
        "error": error,
        "log": scenario.log,
        "mails": scenario.show(&mails.get("mails").expect("the mails")).expect("the mails"),
        "entities": scenario.entities().expect("the entities"),
        "rows": rows(connection, &tables),
    })
}

/// The rows of each table in one order, because a database gives them in any.
/// PHP writes an empty map as a list.
fn sorted(mut result: Json) -> Json {
    for name in ["rows", "entities"] {
        if result[name].as_array().is_some_and(Vec::is_empty) {
            result[name] = json!({});
        }
    }
    if let Some(tables) = result["rows"].as_object_mut() {
        for rows in tables.values_mut() {
            let rows = rows.as_array_mut().expect("the rows");
            rows.sort_by_cached_key(|row| {
                let row: BTreeMap<&String, &Json> =
                    row.as_object().expect("a row").iter().collect();
                serde_json::to_string(&row).expect("JSON")
            });
        }
    }
    result
}

const MAIL_RECORDER: &str = "MailRecorder";

/// Keeps the mails, which the templates of a later phase write.
fn declare_mail_recorder() {
    Class::new(MAIL_RECORDER)
        .extends(r"Sylius\Component\Mailer\Renderer\Adapter\AbstractAdapter")
        .property("array $mails = []")
        .method("render($email, array $data = [])", |this, arguments| {
            let mail = [arguments[0].call("getCode", &[])?, arguments[1].clone()];
            this.assign_item("mails", &[None], PhpArray::list(mail).into())?;
            construct(
                r"Sylius\Component\Mailer\Renderer\RenderedEmail",
                &[&"A subject".into(), &"A body".into()],
            )
        })
        .register();
}

/// The transports of the messages.
const SYNC: [&str; 2] = [
    "SYLIUS_MESSENGER_TRANSPORT_MAIN_DSN",
    "SYLIUS_MESSENGER_TRANSPORT_CATALOG_PROMOTION_REMOVAL_DSN",
];

/// A new kernel with its entity manager. With `is_sync`, a message runs at once, and not in a worker.
fn start(url: &str, is_sync: bool) -> Started {
    static DECLARED: Once = Once::new();
    let mut globals = Globals::new();
    globals.env.insert("DATABASE_URL", url.into());
    globals.server.insert("DATABASE_URL", url.into());
    if is_sync {
        for name in SYNC {
            globals.env.insert(name, "sync://".into());
            globals.server.insert(name, "sync://".into());
        }
    }
    let kernel = common::kernel_with(globals);
    DECLARED.call_once(declare_mail_recorder);
    let mails = construct(MAIL_RECORDER, &[]).expect("the recorder");
    let container = kernel.get_container().expect("the container");
    container
        .set("sylius.email_renderer.adapter.twig", Some(mails.clone()))
        .expect("the renderer");
    let manager = common::entity_manager(&kernel);
    (kernel, manager, mails)
}

/// The kernel for the next scenario, as a worker resets it between two
/// messages.
fn next((kernel, manager, mails): Started) -> Started {
    drop(manager);
    // The container resets only the services that it made, and the registry
    // resets the entity manager.
    common::service(&kernel, "doctrine").expect("the registry");
    let resetter = common::service(&kernel, "services_resetter").expect("the resetter");
    resetter.call("reset", &[]).expect("a reset");
    // The kernel takes each request from the stack at its end. Here the
    // request of a scenario stays there.
    let requests = common::service(&kernel, "request_stack").expect("the requests");
    while !requests.call("pop", &[]).expect("a request").is_null() {}
    let manager = common::entity_manager(&kernel);
    (kernel, manager, mails)
}

/// The name of the database for the scenarios.
fn database() -> String {
    std::env::var("SHOP_DATABASE").unwrap_or_else(|_| "scen_rust".to_owned())
}

/// The scenarios of a directory. `SHOP_SCENARIO` has parts of the names of
/// those to run, with commas; `SHOP_PART` such as `1/2` takes each second one
/// from the first, for more processes at the same time.
fn files(directory: &Path) -> Vec<PathBuf> {
    let only = std::env::var("SHOP_SCENARIO").unwrap_or_default();
    let only: Vec<&str> = only.split(',').collect();
    let mut files: Vec<PathBuf> = fs::read_dir(directory)
        .expect("the scenarios")
        .map(|entry| entry.expect("a file").path())
        .filter(|file| {
            file.extension()
                .is_some_and(|extension| extension == "json")
        })
        .filter(|file| {
            let name = file.file_stem().expect("a name").to_string_lossy();
            only.iter().any(|only| name.contains(only))
        })
        .collect();
    files.sort();
    let part = std::env::var("SHOP_PART").unwrap_or_else(|_| "0/1".to_owned());
    let (part, parts) = part.split_once('/').expect("a part");
    let number = |text: &str| text.parse::<usize>().expect("a number");
    files
        .into_iter()
        .skip(number(part))
        .step_by(number(parts))
        .collect()
}

#[rstest]
#[case::mysql("mysql", MYSQL)]
#[case::postgresql("postgresql", POSTGRESQL)]
fn the_database_is_that_of_php(#[case] platform: &str, #[case] url: &str) {
    let out = common::path("SHOP_OUT", "/tmp/sylius/out").join("scenarios");
    fs::create_dir_all(&out).expect("the directory");
    let scenarios = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/scenarios");
    let mut different = Vec::new();
    let mut started = None;
    let url = url.replace("SCHEMA", &database());
    for file in files(&common::path(
        "SHOP_SCENARIOS",
        &scenarios.display().to_string(),
    )) {
        let name = file.file_stem().expect("a name").display().to_string();
        let is_sync = name.starts_with("sync_");
        let shop = started
            .take()
            .filter(|(_, was_sync)| *was_sync == is_sync)
            .map_or_else(|| start(&url, is_sync), |(shop, _)| shop);
        let name = format!("{name}_{platform}.json");
        let made = sorted(run(&shop, platform, &file));
        let text = serde_json::to_string_pretty(&made).expect("JSON");
        fs::write(out.join(&name), text).expect("the file");
        let recorded = common::record().join("scenarios").join(&name);
        let recorded = fs::read(recorded).expect("the recording");
        let recorded = sorted(serde_json::from_slice(&recorded).expect("JSON"));
        if made != recorded {
            different.push(name);
        }
        started = Some((next(shop), is_sync));
    }
    assert!(different.is_empty(), "not as in PHP: {different:?}");
}
