//! The responses of `AbstractController::file()` and `stream()`, compared
//! with PHP (`oracle/record_controller_responses.php`).
//!
//! Upstream: none

#![expect(clippy::unwrap_used, reason = "a panic is a test failure")]

use php_class::prelude::*;
use rstest::rstest;
use symfony_http_foundation::php::{OutputCall, with_output};
use symfony_http_foundation::response_object::ResponseObject;
use symfony_objects::controller::abstract_controller;

/// A controller with a container that has only a `twig` service: its one
/// template is `Hello {{ name }}`.
fn controller() -> Value {
    symfony_objects::declare();
    Class::new("TestTwig")
        .method("render(string $name, array $context): string", |_, args| {
            let name = args[1].item(&"name".into())?.text()?;
            Ok(format!("Hello {name}").into())
        })
        .register();
    Class::new("TestContainer")
        .implements(&[r"Psr\Container\ContainerInterface"])
        .method("has(string $id): bool", |_, args| {
            Ok((args[0] == "twig".into()).into())
        })
        .method("get(string $id): mixed", |_, _| construct("TestTwig", &[]))
        .register();
    Class::new("TestController")
        .extends(abstract_controller::CLASS)
        .register();
    let controller = construct("TestController", &[]).unwrap();
    let container = construct("TestContainer", &[]).unwrap();
    controller.call("setContainer", &[&container]).unwrap();
    controller
}

/// The class, the status and the disposition of a response, and what it
/// sends.
fn sent(response: &Value) -> serde_json::Value {
    let disposition = response.get("headers").unwrap();
    let disposition = disposition.call("get", &[&"Content-Disposition".into()]);
    let disposition = disposition.unwrap();
    let disposition = (!disposition.is_null()).then(|| disposition.text().unwrap());
    let object = response.as_object().unwrap();
    let status = response.call("getStatusCode", &[]).unwrap();
    let handle = ResponseObject::handle(response).unwrap();
    handle.with_mut(|response| response.send_content().map(|_| ()).unwrap());
    let body: String = with_output(|output| {
        let calls = output.calls.drain(..);
        let echoed = calls.filter_map(|call| match call {
            OutputCall::Echo(text) => Some(text.to_string_lossy().into_owned()),
            _ => None,
        });
        echoed.collect()
    });
    serde_json::json!([object.class(), status.int(), disposition, body])
}

#[rstest]
#[case::file("file")]
#[case::file_with_a_name("file_with_a_name")]
#[case::stream("stream")]
#[case::stream_of_a_response("stream_of_a_response")]
fn a_controller_gives_the_response_of_php(#[case] name: &str) {
    let controller = controller();
    let directory = std::env::temp_dir().join(format!("controller-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let path = directory.join("répond.txt");
    std::fs::write(&path, "the content").unwrap();
    let path = Value::from(path.to_str().unwrap());
    let context = |name: &str| Value::from(php_array! { "name" => name });

    let response = match name {
        "file" => controller.call("file", &[&path]),
        "file_with_a_name" => {
            controller.call("file", &[&path, &"other.txt".into(), &"inline".into()])
        }
        "stream" => controller.call("stream", &[&"page".into(), &context("Ann")]),
        _ => {
            let class = r"Symfony\Component\HttpFoundation\StreamedResponse";
            let given = construct(class, &[&Value::Null, &202.into()]).unwrap();
            controller.call("stream", &[&"page".into(), &context("Bob"), &given])
        }
    };

    let sent = sent(&response.unwrap());
    std::fs::remove_dir_all(&directory).unwrap();
    let recorded: serde_json::Value =
        serde_json::from_str(include_str!("recorded/controller_responses.json")).unwrap();
    assert_eq!(sent, recorded[name]);
}
