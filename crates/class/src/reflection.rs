//! `ReflectionClass`, `ReflectionObject`, `ReflectionMethod`,
//! `ReflectionProperty` and the objects that they give, for the classes that
//! are declared.
//!
//! The declarations have no doc comments or files, so that the methods for
//! these give what PHP gives when there are none. `getAttributes()` gives the
//! attributes that the declaration names with their namespace.
//!
//! Upstream: none

use std::sync::Arc;

use php2rs_compatibility_tools::value::reflection::{
    MethodInfo, ParameterInfo, ParameterKind, PropertyInfo, PropertyKind, Type, Visibility,
};
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, PhpString, Thrown, Value, ops};
use php2rs_doctrine_orm::object::EntityObject;
use symfony_type_info::class_table::{self, ClassEntry, ClassKind};

use crate::attributes::{Attribute, attributes_of};
use crate::value::{Php as _, call_static};
use crate::{Outcome, construct as construct_value, php};

const CLASS: &str = "ReflectionClass";
const OBJECT: &str = "ReflectionObject";
const METHOD: &str = "ReflectionMethod";
const PROPERTY: &str = "ReflectionProperty";
/// The code of the exception for a class that does not exist.
const NO_CLASS: i64 = -1;

/// `new $class(...$arguments)` of a reflection class.
pub(crate) fn construct(class: &str, arguments: &[&Value]) -> Option<Outcome> {
    let [subject, rest @ ..] = arguments else {
        return None;
    };
    // Only for a class of reflection: the text of an object can have effects.
    let name = || {
        rest.first()
            .map_or_else(|| Ok(String::new()), |name| name.text())
    };
    match class {
        CLASS | OBJECT => Some(class_of(subject).map(|entry| {
            Value::new_object(ReflectedClass {
                class: if class == OBJECT { OBJECT } else { CLASS },
                entry,
            })
        })),
        METHOD => Some(name().and_then(|name| method(&class_of(subject)?.info.name, &name))),
        PROPERTY => Some(name().and_then(|name| property(&*class_of(subject)?, &name))),
        _ => None,
    }
}

/// `new ReflectionClass($name)`.
///
/// # Errors
///
/// The `ReflectionException` of PHP when there is no such class.
pub fn reflection_class(name: &str) -> Outcome {
    construct_value(CLASS, &[&Value::from(name)])
}

fn exception(message: String, code: i64) -> Thrown {
    Thrown::new("ReflectionException", message, code)
}

/// The declaration of the class of an object, or of that name.
fn class_of(subject: &Value) -> Outcome<Arc<ClassEntry>> {
    let name = match subject {
        Value::Object(object) => object.class().to_owned(),
        name => name.text()?,
    };
    class_table::get(name.trim_start_matches('\\'))
        .ok_or_else(|| exception(format!("Class \"{name}\" does not exist"), NO_CLASS))
}

fn method(class: &str, name: &str) -> Outcome {
    class_table::method(class, name)
        .map(|info| Value::new_object(ReflectedMethod { info }))
        .ok_or_else(|| exception(format!("Method {class}::{name}() does not exist"), 0))
}

fn property(entry: &ClassEntry, name: &str) -> Outcome {
    let class = &entry.info.name;
    entry
        .info
        .get_property(name)
        .map(property_of)
        .ok_or_else(|| exception(format!("Property {class}::${name} does not exist"), 0))
}

fn property_of(info: &PropertyInfo) -> Value {
    Value::new_object(ReflectedProperty { info: info.clone() })
}

/// Whether the class has the property; a private one of a parent does not count.
pub(crate) fn has_property(class: &str, name: &str) -> bool {
    class_of(&class.into()).is_ok_and(|entry| entry.info.get_property(name).is_some())
}

/// The property of the class or of one of its parents, a private one too, as
/// Doctrine finds the property of a field.
///
/// # Errors
///
/// The `ReflectionException` of PHP when there is no such class or property.
pub fn declared_property(class: &str, name: &str) -> Outcome {
    let entry = class_of(&class.into())?;
    let mut private = entry.info.parent_private_properties.iter();
    match private.find(|property| property.name == name) {
        Some(property) if entry.info.get_property(name).is_none() => Ok(property_of(property)),
        _ => property(&entry, name),
    }
}

fn texts<'t>(texts: impl IntoIterator<Item = &'t String>) -> Value {
    PhpArray::list(texts.into_iter().map(|text| Value::from(text.as_str()))).into()
}

/// The methods that say that there are no comments, files and so on.
fn without_source(name: &str) -> Option<Value> {
    Some(match name {
        "gettraitnames" => PhpArray::new().into(),
        "getdoccomment" | "getfilename" | "ispromoted" => false.into(),
        "setaccessible" => Value::Null,
        _ => return None,
    })
}

fn is_visibility(name: &str, visibility: Visibility) -> Option<Value> {
    Some(
        match name {
            "ispublic" => visibility == Visibility::Public,
            "isprotected" => visibility == Visibility::Protected,
            "isprivate" => visibility == Visibility::Private,
            _ => return None,
        }
        .into(),
    )
}

/// `$object->name` and `$object->class`, the public properties of each
/// reflection object.
fn names(name: &str, class: Option<&str>) -> PhpArray {
    let mut names = PhpArray::new();
    names.insert("name", name.into());
    if let Some(class) = class {
        names.insert("class", class.into());
    }
    names
}

#[derive(Debug)]
struct ReflectedClass {
    class: &'static str,
    entry: Arc<ClassEntry>,
}

impl ReflectedClass {
    fn call(&self, method_name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let info = &self.entry.info;
        let text = || arguments.first().unwrap_or(&Value::Null).text();
        let is_interface = self.entry.kind == ClassKind::Interface;
        let (namespace, short) = info.name.rsplit_once('\\').unwrap_or(("", &info.name));
        Ok(Some(match method_name {
            "getname" => info.name.as_str().into(),
            "getshortname" => short.into(),
            "getnamespacename" => namespace.into(),
            "innamespace" => (!namespace.is_empty()).into(),
            "isinterface" => is_interface.into(),
            "isenum" => matches!(self.entry.kind, ClassKind::Enum { .. }).into(),
            "isabstract" => self.is_abstract().into(),
            "isinstantiable" => (self.entry.kind == ClassKind::Class
                && !self.is_abstract()
                && info.constructor().is_none_or(MethodInfo::is_public))
            .into(),
            "isanonymous" => info.is_anonymous().into(),
            "isinternal" => info.internal.into(),
            "implementsinterface" => self.implements_interface(&text()?)?.into(),
            "issubclassof" => class_table::is_subclass_of(&info.name, &text()?).into(),
            "isinstance" => arguments
                .first()
                .is_some_and(|object| object.is_a(&info.name))
                .into(),
            "getinterfacenames" => texts(&class_table::class_implements(&info.name)),
            "getparentclass" => match info.parent() {
                Some(parent) => reflection_class(parent)?,
                None => false.into(),
            },
            "hasproperty" => info.has_property(&text()?).into(),
            "getproperty" => property(&self.entry, &text()?)?,
            "getproperties" => PhpArray::list(info.properties.iter().map(property_of)).into(),
            "hasmethod" => class_table::method(&info.name, &text()?).is_some().into(),
            "getmethod" => method(&info.name, &text()?)?,
            "getmethods" => {
                let methods = info.methods.iter().cloned();
                PhpArray::list(methods.map(|info| Value::new_object(ReflectedMethod { info })))
                    .into()
            }
            "getconstructor" => match info.constructor() {
                Some(constructor) => method(&info.name, &constructor.name)?,
                None => Value::Null,
            },
            "newinstance" => self.new_instance(arguments)?,
            "newinstanceargs" => {
                self.new_instance(&php::values(arguments.first().unwrap_or(&Value::Null))?)?
            }
            "getattributes" => attributes(&info.name, "", arguments)?,
            "newinstancewithoutconstructor" => EntityObject::object(&info.name)
                .map(Value::Object)
                .ok_or_else(|| exception(format!("Class \"{}\" does not exist", info.name), -1))?,
            _ => return Ok(without_source(method_name)),
        }))
    }

    /// An interface with methods is abstract too.
    fn is_abstract(&self) -> bool {
        let source = &self.entry.source;
        source.is_abstract
            || !source.abstract_methods.is_empty()
            || (self.entry.kind == ClassKind::Interface && !self.entry.info.methods.is_empty())
    }

    fn implements_interface(&self, interface: &str) -> Outcome<bool> {
        let interface = interface.trim_start_matches('\\');
        match class_table::get(interface) {
            Some(entry) if entry.kind == ClassKind::Interface => {
                Ok(class_table::is_a(&self.entry.info.name, interface))
            }
            Some(_) => Err(exception(format!("{interface} is not an interface"), 0)),
            None => Err(exception(
                format!("Interface \"{interface}\" does not exist"),
                0,
            )),
        }
    }

    fn new_instance(&self, arguments: &[Value]) -> Outcome {
        construct_value(&self.entry.info.name, &arguments.iter().collect::<Vec<_>>())
    }
}

impl PhpObject for ReflectedClass {
    fn class(&self) -> &str {
        self.class
    }

    fn properties(&self) -> PhpArray {
        names(&self.entry.info.name, None)
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class, CLASS | "Reflector" | "Stringable")
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

#[derive(Debug)]
struct ReflectedMethod {
    info: MethodInfo,
}

impl ReflectedMethod {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let info = &self.info;
        Ok(Some(match name {
            "getname" | "getshortname" => info.name.as_str().into(),
            "isstatic" => info.is_static().into(),
            "isconstructor" => info.name.eq_ignore_ascii_case("__construct").into(),
            "getdeclaringclass" => reflection_class(&info.class)?,
            "getnumberofparameters" => count(info.number_of_parameters()),
            "getnumberofrequiredparameters" => count(info.number_of_required_parameters()),
            "getparameters" => {
                let parameters = info.parameters.iter().cloned().enumerate();
                PhpArray::list(parameters.map(|(position, info)| {
                    Value::new_object(ReflectedParameter { position, info })
                }))
                .into()
            }
            "getattributes" => attributes(&info.class, &info.name, arguments)?,
            "hasreturntype" => info.return_type.is_some().into(),
            "getreturntype" => type_of(info.return_type.as_ref()),
            "invoke" => self.invoke(arguments.first(), arguments.get(1..).unwrap_or_default())?,
            "invokeargs" => {
                let list = arguments
                    .get(1)
                    .map_or_else(|| Ok(Vec::new()), php::values)?;
                self.invoke(arguments.first(), &list)?
            }
            _ => {
                return Ok(is_visibility(name, info.visibility).or_else(|| without_source(name)));
            }
        }))
    }

    fn invoke(&self, object: Option<&Value>, arguments: &[Value]) -> Outcome {
        let arguments: Vec<&Value> = arguments.iter().collect();
        match object {
            Some(object @ Value::Object(_)) => object.call(&self.info.name, &arguments),
            _ => call_static(&self.info.class, &self.info.name, &arguments),
        }
    }
}

fn count(number: usize) -> Value {
    i64::try_from(number).unwrap_or(i64::MAX).into()
}

impl PhpObject for ReflectedMethod {
    fn class(&self) -> &'static str {
        METHOD
    }

    fn properties(&self) -> PhpArray {
        names(&self.info.name, Some(&self.info.class))
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(
            class,
            METHOD | "ReflectionFunctionAbstract" | "Reflector" | "Stringable"
        )
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

/// `getAttributes($name, $flags)` of a member.
fn attributes(class: &str, member: &str, arguments: &[Value]) -> Outcome {
    let filter = match arguments.first() {
        None | Some(Value::Null) => None,
        Some(name) => Some(name.text()?),
    };
    // ReflectionAttribute::IS_INSTANCEOF
    let with_children = arguments
        .get(1)
        .is_some_and(|flags| ops::to_int(flags) == 2);
    let mut attributes = attributes_of(class, member);
    if let Some(filter) = filter {
        attributes.retain(|attribute| {
            attribute.name.eq_ignore_ascii_case(&filter)
                || (with_children && class_table::is_a(&attribute.name, &filter))
        });
    }
    let attributes = attributes.into_iter().map(ReflectedAttribute);
    Ok(PhpArray::list(attributes.map(Value::new_object)).into())
}

#[derive(Debug)]
struct ReflectedAttribute(Attribute);

impl ReflectedAttribute {
    /// `getArguments()`.
    fn arguments(&self) -> PhpArray {
        let mut arguments = PhpArray::new();
        for (name, value) in &self.0.arguments {
            arguments.insert(name.as_str(), value.clone());
        }
        arguments
    }

    fn new_instance(&self) -> Outcome {
        let class = self.0.name.as_str();
        let parameters = class_table::method(class, "__construct")
            .map_or_default(|constructor| constructor.parameters);
        let given: Vec<Option<&Value>> = parameters
            .iter()
            .enumerate()
            .map(|(position, parameter)| self.0.argument(&parameter.name, position))
            .collect();
        let count = given
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |last| last + 1);
        // A named argument can come after one that is not given.
        let defaults: Vec<Value> = parameters
            .iter()
            .map(|parameter| parameter.default.clone().unwrap_or_default())
            .collect();
        let given: Vec<&Value> = given
            .into_iter()
            .zip(&defaults)
            .take(count)
            .map(|(given, default)| given.unwrap_or(default))
            .collect();
        construct_value(class, &given)
    }
}

impl PhpObject for ReflectedAttribute {
    fn class(&self) -> &'static str {
        "ReflectionAttribute"
    }

    fn properties(&self) -> PhpArray {
        names(&self.0.name, None)
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class, "ReflectionAttribute" | "Reflector")
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        Some(match name.to_ascii_lowercase().as_str() {
            "getname" => Ok(self.0.name.as_str().into()),
            "getarguments" => Ok(self.arguments().into()),
            "newinstance" => self.new_instance(),
            _ => return None,
        })
    }
}

#[derive(Debug)]
struct ReflectedParameter {
    position: usize,
    info: ParameterInfo,
}

impl ReflectedParameter {
    fn call(&self, name: &str) -> Option<Value> {
        let info = &self.info;
        let is_optional = info.kind != ParameterKind::Required;
        Some(match name {
            "getname" => info.name.as_str().into(),
            "getposition" => count(self.position),
            "hastype" => info.ty.is_some().into(),
            "gettype" => type_of(info.ty.as_ref()),
            "allowsnull" => info.ty.as_ref().is_none_or(Type::allows_null).into(),
            "isoptional" => is_optional.into(),
            "isvariadic" => (info.kind == ParameterKind::Variadic).into(),
            "isdefaultvalueavailable" => (info.kind == ParameterKind::Optional).into(),
            "getdefaultvalue" => info.default.clone().unwrap_or_default(),
            "getattributes" => PhpArray::new().into(),
            name => return without_source(name),
        })
    }
}

impl PhpObject for ReflectedParameter {
    fn class(&self) -> &'static str {
        "ReflectionParameter"
    }

    fn properties(&self) -> PhpArray {
        names(&self.info.name, None)
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class, "ReflectionParameter" | "Reflector" | "Stringable")
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase()).map(Ok)
    }
}

#[derive(Debug)]
struct ReflectedProperty {
    info: PropertyInfo,
}

impl ReflectedProperty {
    fn call(&self, name: &str, arguments: &[Value]) -> Outcome<Option<Value>> {
        let info = &self.info;
        let object = arguments.first().unwrap_or(&Value::Null);
        Ok(Some(match name {
            "getname" => info.name.as_str().into(),
            "isstatic" => info.is_static().into(),
            "isreadonly" => (info.kind == PropertyKind::Readonly).into(),
            "getdeclaringclass" => reflection_class(&info.class)?,
            "hastype" => info.ty.is_some().into(),
            "gettype" => type_of(info.ty.as_ref()),
            "getattributes" => attributes(&info.class, &format!("${}", info.name), arguments)?,
            "hasdefaultvalue" => info.initial_value().is_some().into(),
            "getdefaultvalue" => info.initial_value().unwrap_or_default(),
            "getvalue" => object.get(&info.name)?,
            "setvalue" => {
                object.set(&info.name, arguments.get(1).cloned().unwrap_or_default())?;
                Value::Null
            }
            "isinitialized" => object
                .as_object()
                .and_then(|object| object.downcast_ref::<EntityObject>())
                .is_none_or(|object| object.get(&info.name).is_some())
                .into(),
            _ => {
                return Ok(is_visibility(name, info.visibility).or_else(|| without_source(name)));
            }
        }))
    }
}

impl PhpObject for ReflectedProperty {
    fn class(&self) -> &'static str {
        PROPERTY
    }

    fn properties(&self) -> PhpArray {
        names(&self.info.name, Some(&self.info.class))
    }

    fn instance_of(&self, class: &str) -> bool {
        matches!(class, PROPERTY | "Reflector" | "Stringable")
    }

    fn call_method(&self, name: &str, arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase(), arguments).transpose()
    }
}

#[derive(Debug)]
struct ReflectedType(Type);

/// The type as `getType()` gives it: `null` when there is none.
fn type_of(kind: Option<&Type>) -> Value {
    kind.map_or(Value::Null, |kind| {
        Value::new_object(ReflectedType(kind.clone()))
    })
}

impl ReflectedType {
    fn call(&self, name: &str) -> Option<Value> {
        Some(match name {
            "allowsnull" => self.0.allows_null().into(),
            "getname" => self.0.name()?.into(),
            "isbuiltin" => Type::named(self.0.name()?).is_builtin().into(),
            "gettypes" if self.0.name().is_none() => {
                let members = match &self.0 {
                    Type::Intersection(members) | Type::Union(members) => members.as_slice(),
                    Type::Named(_) => &[],
                };
                PhpArray::list(members.iter().map(|member| type_of(Some(member)))).into()
            }
            _ => return None,
        })
    }
}

impl PhpObject for ReflectedType {
    fn class(&self) -> &'static str {
        match &self.0 {
            kind if kind.name().is_some() => "ReflectionNamedType",
            Type::Intersection(_) => "ReflectionIntersectionType",
            _ => "ReflectionUnionType",
        }
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == self.class() || matches!(class, "ReflectionType" | "Stringable")
    }

    fn to_php_string(&self) -> Option<PhpString> {
        Some(self.0.to_string().into())
    }

    fn call_method(&self, name: &str, _arguments: &[Value]) -> Option<Outcome> {
        self.call(&name.to_ascii_lowercase()).map(Ok)
    }
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::{Thrown, Value};
    use rstest::{fixture, rstest};

    use crate::{Class, Php as _, construct};

    #[rstest]
    fn new_does_not_read_the_text_of_an_argument() {
        Class::new("Test\\NoText")
            .method("__toString(): string", |_, _| {
                Err(Thrown::new("Error", "It was read.", 0))
            })
            .register();
        Class::new("Test\\Two")
            .property("public mixed $second = null")
            .method("__construct(mixed $first, mixed $second)", |this, args| {
                this.set("second", args[1].clone())?;
                Ok(Value::Null)
            })
            .register();
        let text = construct("Test\\NoText", &[]).expect("an object");
        let made = construct("Test\\Two", &[&text, &text]).expect("an object");
        assert!(
            made.get("second")
                .expect("the property")
                .is_a("Test\\NoText")
        );
    }

    /// A class with an attribute on each kind of member, and its child.
    #[fixture]
    fn child() -> Value {
        Class::new("Test\\Mark")
            .implements(&["Test\\Marker"])
            .property("public $first")
            .property("public $second")
            .method("__construct($first = 1, $second = 2)", |this, args| {
                this.set("first", args[0].clone())?;
                this.set("second", args[1].clone())?;
                Ok(Value::Null)
            })
            .register();
        let parent = Class::new("Test\\Marked")
            .property("private $field")
            .method("run()", |_, _| Ok(Value::Null))
            .attribute("", "Test\\Mark", &[("0", "class".into())])
            .attribute("", "Short", &[])
            .attribute("run", "Test\\Mark", &[("second", "method".into())])
            .attribute("$field", "Test\\Mark", &[]);
        parent.register();
        Class::new("Test\\MarkedChild")
            .extends("Test\\Marked")
            .register();
        construct("ReflectionClass", &[&"Test\\MarkedChild".into()]).expect("a reflection")
    }

    fn marks(member: &Value, filter: &[&Value]) -> Vec<(Value, Value)> {
        let attributes = member.call("getAttributes", filter).expect("the list");
        let marks = attributes.pairs().expect("a list").into_iter();
        let marks = marks.map(|(_, attribute)| {
            let mark = attribute.call("newInstance", &[]).expect("an object");
            (mark.get("first").unwrap(), mark.get("second").unwrap())
        });
        marks.collect()
    }

    /// PHP does not inherit the attributes of a class, but a method of the
    /// parent keeps its own.
    #[rstest]
    #[case::of_the_class("getParentClass", &[], vec![("class".into(), 2.into())])]
    #[case::of_the_child("getName", &[], vec![])]
    #[case::of_a_method("getMethod", &["run"], vec![(1.into(), "method".into())])]
    fn attributes_are_read_by_reflection(
        child: Value,
        #[case] member: &str,
        #[case] name: &[&str],
        #[case] expected: Vec<(Value, Value)>,
    ) {
        let name: Vec<Value> = name.iter().map(|name| (*name).into()).collect();
        let member = match member {
            "getName" => child,
            method => child
                .call(method, &name.iter().collect::<Vec<_>>())
                .unwrap(),
        };

        assert_eq!(marks(&member, &[]), expected);
    }

    #[rstest]
    #[case::the_class_itself("Test\\Mark", 0, 1)]
    #[case::an_interface_without_the_flag("Test\\Marker", 0, 0)]
    #[case::another_class("Test\\Marked", 2, 0)]
    fn attributes_are_filtered(
        child: Value,
        #[case] filter: &str,
        #[case] flags: i64,
        #[case] count: usize,
    ) {
        let parent = child.call("getParentClass", &[]).unwrap();

        let found = marks(&parent, &[&filter.into(), &flags.into()]);

        assert_eq!(found.len(), count);
    }
}
