//! The gateway, the masks, the requests and the storage in files, recorded by
//! `oracle/record_payum_core.php`.
//!
//! Upstream: none

use std::cell::RefCell;

use php_class::prelude::*;
use php2rs_compatibility_tools::value::Thrown;

const ACTION: &str = "TestAction";
const EXTENSION: &str = "TestExtension";
const KEPT: &str = "TestModel";
const MODEL: &str = r"Payum\Core\Model\ArrayObject";

thread_local! {
    static LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(line: String) {
    LOG.with_borrow_mut(|lines| lines.push(line));
}

fn declare() {
    payum::declare();
    Class::new(ACTION)
        .implements(&[r"Payum\Core\Action\ActionInterface"])
        .property("private string $does")
        .setter("__construct(string $does)", "does")
        .method("execute($request)", |this, _| {
            let does = this.get("does")?.text()?;
            log(format!("execute {does}"));
            match does.as_str() {
                "throw" => Err(php::exception(
                    "LogicException",
                    &[&"from the action".into(), &3.into()],
                )?),
                "reply" => Err(php::exception(
                    r"Payum\Core\Reply\HttpRedirect",
                    &[&"/there".into()],
                )?),
                _ => Ok(Value::Null),
            }
        })
        .method("supports($request)", |_, args| {
            Ok(args[0].is_a(r"Payum\Core\Request\Capture").into())
        })
        .register();
    Class::new(KEPT)
        .extends(MODEL)
        .property("public $id")
        .register();
    Class::new(EXTENSION)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .property("private string $does")
        .setter("__construct(string $does)", "does")
        .method("onPreExecute($context)", |_, args| note("pre", &args[0]))
        .method("onExecute($context)", |_, args| note("on", &args[0]))
        .method("onPostExecute($context)", post_execute)
        .register();
}

fn post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    note("post", context)?;
    let runtime = |message: &str, code: i64, previous: &Value| {
        php::exception(
            "RuntimeException",
            &[&message.into(), &code.into(), previous],
        )
    };
    match this.get("does")?.text()?.as_str() {
        "throw" => Err(runtime("from the extension", 4, &Value::Null)?),
        "wrap" => Err(runtime("wrapped", 5, &context.call("getException", &[])?)?),
        "chain" => {
            let inner = construct("LogicException", &[&"inner".into(), &7.into()])?;
            Err(runtime("outer", 6, &inner)?)
        }
        "forgive" => context.call("setException", &[&Value::Null]),
        _ => Ok(Value::Null),
    }
}

/// Writes the state of the context.
fn note(when: &str, context: &Value) -> Outcome {
    let previous = php::count(&[&context.call("getPrevious", &[])?])?.int();
    let action = context.call("getAction", &[])?;
    let reply = match context.call("getReply", &[])? {
        Value::Null => "-".to_owned(),
        reply => php::get_class(&[&reply])?.text()?,
    };
    let exception = match context.call("getException", &[])? {
        Value::Null => "-".to_owned(),
        exception => exception.call("getMessage", &[])?.text()?,
    };
    let action = if action.is_truthy() { "action" } else { "-" };
    log(format!("{when} {previous} {action} {reply} {exception}"));
    Ok(Value::Null)
}

fn recorded(name: &str) -> Vec<Value> {
    declare();
    let recorded: Value = include_str!("vectors/core.json").into();
    let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
    let recorded = recorded.item(&name.into()).unwrap().pairs().unwrap();
    recorded.into_iter().map(|(_, value)| value).collect()
}

fn part(list: &Value, index: i64) -> Value {
    list.item(&index.into()).unwrap()
}

/// The exception and the ones before it.
fn chain(thrown: Thrown) -> Outcome<Vec<Value>> {
    let mut chain = Vec::new();
    let mut exception = php::caught(thrown);
    while !exception.is_null() {
        let message = if exception.is_a(r"Payum\Core\Reply\HttpRedirect") {
            exception.call("getUrl", &[])?
        } else {
            exception.call("getMessage", &[])?
        };
        let class = php::get_class(&[&exception])?;
        let code = exception.call("getCode", &[])?;
        chain.push(php_array![class, message, code].into());
        exception = exception.call("getPrevious", &[])?;
    }
    Ok(chain)
}

fn execute(action: &str, extension: &str, catch_reply: &Value) -> Outcome {
    let gateway = construct(r"Payum\Core\Gateway", &[])?;
    if action != "none" {
        gateway.call("addAction", &[&construct(ACTION, &[&action.into()])?])?;
    }
    gateway.call(
        "addExtension",
        &[&construct(EXTENSION, &[&extension.into()])?],
    )?;
    let request = construct(r"Payum\Core\Request\Capture", &[&"model".into()])?;
    gateway.call("execute", &[&request, catch_reply])
}

#[test]
fn a_gateway_calls_its_action_and_its_extensions_as_in_php() {
    let differences: Vec<(Value, Value, Value)> = recorded("gateway")
        .into_iter()
        .filter_map(|case| {
            LOG.take();
            let [action, extension] = [0, 1].map(|index| part(&case, index).text().unwrap());
            let result = match execute(&action, &extension, &part(&case, 2)) {
                Ok(Value::Null) => vec![Value::Null],
                Ok(reply) => vec![php::get_class(&[&reply]).unwrap()],
                Err(thrown) => chain(thrown).unwrap(),
            };
            let result = Value::from(PhpArray::list(result));
            let lines = Value::from(PhpArray::list(LOG.take().into_iter().map(Value::from)));
            let is_same = same(&result, &part(&case, 3)) && same(&lines, &part(&case, 4));
            (!is_same).then_some((case, result, lines))
        })
        .collect();

    assert!(differences.is_empty(), "{differences:#?}");
}

#[test]
fn the_masks_are_those_of_php() {
    for case in recorded("mask") {
        let arguments = part(&case, 0).pairs().unwrap();
        let arguments: Vec<&Value> = arguments.iter().map(|(_, argument)| argument).collect();

        let masked = call_static(r"Payum\Core\Security\Util\Mask", "mask", &arguments).unwrap();

        assert_eq!(part(&case, 1).text().unwrap(), masked.text().unwrap());
    }
}

#[test]
fn the_texts_of_requests_and_values_are_those_of_php() {
    let request = |class: &str, model: Value| construct(class, &[&model]).unwrap();
    let object = || construct(MODEL, &[]).unwrap();
    let requests = [
        request(r"Payum\Core\Request\Capture", "text".into()),
        request(r"Payum\Core\Request\Capture", php_array!["a" => 1].into()),
        request(r"Payum\Core\Request\Capture", object()),
        request(r"Payum\Core\Request\Sync", Value::Null),
        request(r"Payum\Core\Request\GetHumanStatus", 5.into()),
    ];
    let values = [
        1.into(),
        1.5.into(),
        true.into(),
        "text".into(),
        Value::Null,
        php_array![1].into(),
        object(),
    ];
    let humanify = |method: &str, arguments: &[&Value]| {
        let text = call_static(r"Payum\Core\Debug\Humanify", method, arguments);
        text.unwrap().text().unwrap()
    };

    let mut found: Vec<String> = requests
        .iter()
        .map(|request| humanify("request", &[request]))
        .collect();
    for value in &values {
        found.push(humanify("value", &[value]));
        found.push(humanify("value", &[value, &false.into()]));
    }

    let expected: Vec<String> = recorded("humanify")
        .iter()
        .map(|text| text.text().unwrap())
        .collect();
    assert_eq!(expected, found);
}

#[test]
fn a_status_has_the_value_of_php() {
    for case in recorded("status") {
        let name = part(&case, 0).text().unwrap();
        let request = construct(r"Payum\Core\Request\GetHumanStatus", &[&"m".into()]).unwrap();
        request.call(&format!("mark{name}"), &[]).unwrap();

        let found = php_array![
            name.clone(),
            request.call("getValue", &[]).unwrap(),
            request.call(&format!("is{name}"), &[]).unwrap(),
            request.call("isCaptured", &[]).unwrap(),
        ];

        assert!(same(&case, &found.into()), "{case:?}");
    }
}

#[test]
fn a_post_redirect_has_the_page_of_php() {
    let expected = recorded("post");
    let fields = php_array!["name" => "<v>", "o" => 1];
    let address = "http://shop.test/?a=\"b\"&c";
    let class = r"Payum\Core\Reply\HttpPostRedirect";
    let reply = construct(class, &[&address.into(), &fields.into()]).unwrap();

    let found = ["getContent", "getStatusCode", "getHeaders"];
    let found = found.map(|getter| reply.call(getter, &[]).unwrap());

    assert_eq!(format!("{expected:?}"), format!("{found:?}"));
}

#[test]
fn a_sensitive_value_does_not_show_itself() {
    let expected = recorded("sensitive");
    let value = construct(r"Payum\Core\Security\SensitiveValue", &[&"secret".into()]).unwrap();

    let found = [
        value.call("__toString", &[]).unwrap(),
        php::json_encode(&[&value]).unwrap(),
        value.call("peek", &[]).unwrap(),
        php::serialize(&[&construct(MODEL, &[]).unwrap()]).unwrap(),
    ];

    assert_eq!(format!("{expected:?}"), format!("{found:?}"));
}

#[test]
fn a_model_is_kept_in_a_file() {
    let expected = recorded("storage");
    let folder = std::env::temp_dir().join(format!("payum{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let new_storage = || {
        let folder = Value::from(folder.to_str().unwrap());
        let class = r"Payum\Core\Storage\FilesystemStorage";
        construct(class, &[&folder, &KEPT.into(), &"id".into()]).unwrap()
    };
    let storage = new_storage();
    let model = storage.call("create", &[]).unwrap();
    model
        .call("offsetSet", &[&"a".into(), &"b".into()])
        .unwrap();
    storage.call("update", &[&model]).unwrap();
    let identity = storage.call("identify", &[&model]).unwrap();
    let found = new_storage().call("find", &[&identity]).unwrap();

    let mut result = vec![
        storage.call("support", &[&model]).unwrap(),
        identity.call("getClass", &[]).unwrap(),
        same(
            &identity.call("getId", &[]).unwrap(),
            &model.get("id").unwrap(),
        )
        .into(),
        found.item(&"a".into()).unwrap(),
        storage.call("find", &[&"nothing".into()]).unwrap(),
    ];
    storage.call("delete", &[&model]).unwrap();
    let files = std::fs::read_dir(&folder).unwrap().count();
    std::fs::remove_dir(&folder).unwrap();
    result.push(i64::try_from(files).unwrap().into());

    assert_eq!(format!("{expected:?}"), format!("{result:?}"));
}
