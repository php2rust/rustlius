//! Reflection of the classes that are declared.
//!
//! Upstream: none

use php_class::prelude::*;
use rstest::{fixture, rstest};

const PARENT: &str = r"App\Reflected\Node";
const CHILD: &str = r"App\Reflected\Page";
const INTERFACE: &str = r"App\Reflected\Named";

/// The reflection of the declared class.
#[fixture]
#[once]
fn page() -> Value {
    Class::new(PARENT)
        .property("private ?int $id = null")
        .property("protected string $name = ''")
        .register();
    Class::new(CHILD)
        .extends(PARENT)
        .implements(&[INTERFACE])
        .property("private int|string $title = 5")
        .method(
            "setName(string $name, ?int $position = null): void",
            |this, args| {
                this.set("name", args[0].clone())?;
                Ok(Value::Null)
            },
        )
        .register();
    construct("ReflectionClass", &[&CHILD.into()]).unwrap()
}

#[rstest]
#[case::name("getName", CHILD.into())]
#[case::short_name("getShortName", "Page".into())]
#[case::namespace("getNamespaceName", r"App\Reflected".into())]
#[case::interfaces("getInterfaceNames", PhpArray::list([INTERFACE.into()]).into())]
#[case::file("getFileName", false.into())]
fn a_class_describes_itself(page: &Value, #[case] method: &str, #[case] expected: Value) {
    assert_eq!(page.call(method, &[]).unwrap(), expected);
}

#[rstest]
#[case::interface("implementsInterface", INTERFACE, true)]
#[case::parent("isSubclassOf", PARENT, true)]
#[case::itself("isSubclassOf", CHILD, false)]
#[case::method("hasMethod", "setname", true)]
#[case::property("hasProperty", "name", true)]
#[case::private_property_of_the_parent("hasProperty", "id", false)]
fn a_class_answers(
    page: &Value,
    #[case] method: &str,
    #[case] argument: &str,
    #[case] expected: bool,
) {
    let answer = page.call(method, &[&argument.into()]).unwrap();
    assert_eq!(answer, expected.into());
}

#[rstest]
#[case::class("ReflectionClass", &["Missing"], "Class \"Missing\" does not exist")]
#[case::property("ReflectionProperty", &[CHILD, "no"], r"Property App\Reflected\Page::$no does not exist")]
#[case::method("ReflectionMethod", &[CHILD, "no"], r"Method App\Reflected\Page::no() does not exist")]
fn what_does_not_exist_is_an_error(
    #[from(page)] _page: &Value,
    #[case] class: &str,
    #[case] arguments: &[&str],
    #[case] message: &str,
) {
    let arguments: Vec<Value> = arguments.iter().map(|&text| text.into()).collect();
    let error = construct(class, &arguments.iter().collect::<Vec<_>>()).unwrap_err();
    assert_eq!(error.message, message);
}

#[rstest]
fn a_private_property_can_be_written(page: &Value) {
    let page = page.call("newInstance", &[]).unwrap();
    let id = php_class::reflection::declared_property(CHILD, "id").unwrap();
    id.call("setValue", &[&page, &7.into()]).unwrap();
    assert_eq!(id.call("getValue", &[&page]).unwrap(), 7.into());
}

#[rstest]
fn a_parameter_has_its_type(#[from(page)] _page: &Value) {
    let method = construct("ReflectionMethod", &[&CHILD.into(), &"setName".into()]).unwrap();
    let parameters = method.call("getParameters", &[]).unwrap();
    let position = parameters.item(&1.into()).unwrap();
    let kind = position.call("getType", &[]).unwrap();
    assert_eq!(kind.text().unwrap(), "?int");
}

#[rstest]
fn a_property_of_two_types_has_a_union(page: &Value) {
    let title = page.call("getProperty", &[&"title".into()]).unwrap();
    let kind = title.call("getType", &[]).unwrap();
    assert!(kind.is_a("ReflectionUnionType"));
}
