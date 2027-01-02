//! The declaration of a class and the tables that it goes to.

use std::mem;
use std::sync::Arc;

use php2rs_compatibility_tools::value::object::Closure;
use php2rs_compatibility_tools::value::reflection::types::{self, Scope, Type};
use php2rs_compatibility_tools::value::reflection::{
    ClassInfo, MethodInfo, ParameterKind, PropertyInfo, PropertyKind, Visibility,
};
use php2rs_compatibility_tools::value::{Thrown, Value};
use php2rs_doctrine_orm::object::{method, register_listener_method, register_method};
use php2rs_doctrine_persistence::php_reflection;
use symfony_doctrine_bridge::entity_classes;
use symfony_type_info::class_table::{self, ClassKind};
use symfony_validator::constraints::choice;
use symfony_validator::exception::Error as ValidatorError;

use crate::attributes::{self, Attribute};
use crate::signature::{Names, Property, Signature};
use crate::value::{Php, call_static, construct_object};
use crate::{
    Outcome, collection, constants, event, exception, mode, property_types, service, unserialize,
    validation,
};

/// The body of a method. It gets `$this`, and a value for each parameter.
pub type Body = Arc<dyn Fn(&Value, &[Value]) -> Outcome + Send + Sync>;

/// A [`Body`] from a closure.
pub fn body(body: impl Fn(&Value, &[Value]) -> Outcome + Send + Sync + 'static) -> Body {
    Arc::new(body)
}

/// Registers an interface with its methods, for a validation file that has
/// rules for what they give. An interface without this has no methods.
pub fn interface(name: &str, methods: &[&str]) {
    let names = Names {
        namespace: String::new(),
        imports: Vec::new(),
    };
    let info = methods.iter().fold(ClassInfo::new(name), |info, method| {
        info.method(Signature::parse(method, &names).0)
    });
    class_table::declare(info, ClassKind::Interface);
}

/// A PHP class that is not registered yet.
#[derive(Clone)]
#[expect(clippy::struct_excessive_bools, reason = "one for each word of PHP")]
pub struct Class {
    name: String,
    names: Names,
    parent: Option<String>,
    interfaces: Vec<String>,
    is_abstract: bool,
    properties: Vec<Property>,
    methods: Vec<(Signature, Body)>,
    attributes: Vec<Attribute>,
    /// The members of its traits, which PHP lists after its own ones.
    of_traits: Members,
    /// The mode of the file with the next methods.
    is_strict: bool,
}

/// The members that traits give to a class.
#[derive(Clone, Default)]
struct Members {
    properties: Vec<Property>,
    methods: Vec<(Signature, Body)>,
    attributes: Vec<Attribute>,
}

impl Members {
    /// Takes those of another trait.
    fn add(&mut self, other: Self) {
        for property in other.properties {
            // A property of two traits keeps its first place.
            let known = self
                .properties
                .iter_mut()
                .find(|known| known.name == property.name);
            match known {
                Some(known) => *known = property,
                None => self.properties.push(property),
            }
        }
        for (signature, body) in other.methods {
            self.remove_method(&signature.0.name);
            self.methods.push((signature, body));
        }
        self.attributes.extend(other.attributes);
    }

    fn remove_method(&mut self, name: &str) {
        self.methods
            .retain(|(known, _)| !known.0.name.eq_ignore_ascii_case(name));
    }
}

impl Class {
    /// `class $name`.
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            names: Names {
                namespace: name
                    .rsplit_once('\\')
                    .map_or_else(String::new, |(namespace, _)| namespace.to_owned()),
                imports: Vec::new(),
            },
            parent: None,
            interfaces: Vec::new(),
            is_abstract: false,
            properties: Vec::new(),
            methods: Vec::new(),
            attributes: Vec::new(),
            of_traits: Members::default(),
            is_strict: true,
        }
    }

    /// `declare(strict_types=...)` of the file, for the methods that follow.
    /// Without this a file is strict, also that of a trait.
    #[must_use]
    pub const fn strict_types(mut self, is_strict: bool) -> Self {
        self.is_strict = is_strict;
        self
    }

    /// `use ...$classes`: the types can have the short names of these classes.
    #[must_use]
    pub fn import(mut self, classes: &[&str]) -> Self {
        let classes = classes.iter().map(|&class| class.to_owned());
        self.names.imports.extend(classes);
        self
    }

    /// `abstract`.
    #[must_use]
    pub const fn abstract_class(mut self) -> Self {
        self.is_abstract = true;
        self
    }

    /// `extends $class`. The parent must be registered first.
    #[must_use]
    pub fn extends(mut self, class: &str) -> Self {
        self.parent = Some(class.to_owned());
        if exception::is_native(class) {
            return exception::with_properties(self);
        }
        self
    }

    /// `implements ...$interfaces`.
    #[must_use]
    pub fn implements(mut self, interfaces: &[&str]) -> Self {
        self.interfaces
            .extend(interfaces.iter().map(|&interface| interface.to_owned()));
        self
    }

    /// `use $trait`: a function that adds the members of the trait. A member
    /// that the class declares after it replaces the one of the trait.
    #[must_use]
    pub fn uses(mut self, members: impl FnOnce(Self) -> Self) -> Self {
        let own = self.take_members();
        let mut of_traits = mem::take(&mut self.of_traits);
        let is_strict = self.is_strict;
        let mut class = members(self.strict_types(true)).with_members_of_traits();
        of_traits.add(class.take_members());
        class.properties = own.properties;
        class.methods = own.methods;
        class.attributes = own.attributes;
        class.of_traits = of_traits;
        class.strict_types(is_strict)
    }

    fn take_members(&mut self) -> Members {
        Members {
            properties: mem::take(&mut self.properties),
            methods: mem::take(&mut self.methods),
            attributes: mem::take(&mut self.attributes),
        }
    }

    /// The class with the members of its traits after its own ones.
    fn with_members_of_traits(mut self) -> Self {
        let mut of_traits = mem::take(&mut self.of_traits);
        for property in &self.properties {
            let is_other = |known: &Property| known.name != property.name;
            of_traits.properties.retain(is_other);
        }
        for (signature, _) in &self.methods {
            of_traits.remove_method(&signature.0.name);
        }
        self.properties.extend(of_traits.properties);
        self.methods.extend(of_traits.methods);
        self.attributes.extend(of_traits.attributes);
        self
    }

    /// A property, such as `protected ?string $code = null`.
    #[must_use]
    pub fn property(mut self, declaration: &str) -> Self {
        let property = Property::parse(declaration, &self.names);
        let is_other = |known: &Property| known.name != property.name;
        self.properties.retain(is_other);
        self.of_traits.properties.retain(is_other);
        self.properties.push(property);
        self
    }

    /// A method, such as `setCode(?string $code): void`.
    #[must_use]
    pub fn method(
        self,
        declaration: &str,
        run: impl Fn(&Value, &[Value]) -> Outcome + Send + Sync + 'static,
    ) -> Self {
        self.with_body(declaration, body(run))
    }

    fn with_body(mut self, declaration: &str, body: Body) -> Self {
        let signature = Signature::parse(declaration, &self.names);
        self.methods
            .retain(|(known, _)| !known.0.name.eq_ignore_ascii_case(&signature.0.name));
        self.of_traits.remove_method(&signature.0.name);
        let body = if self.is_strict {
            body
        } else {
            coercive(&self.name, signature.0.return_type.clone(), body)
        };
        self.methods.push((signature, body));
        self
    }

    /// A method that gives the property `name`.
    #[must_use]
    pub fn getter(self, declaration: &str, name: &'static str) -> Self {
        self.method(declaration, move |this, _| this.get(name))
    }

    /// A method that sets the property `name`.
    #[must_use]
    pub fn setter(self, declaration: &str, name: &'static str) -> Self {
        self.method(declaration, move |this, args| {
            this.set(name, args[0].clone())?;
            Ok(Value::Null)
        })
    }

    /// A method that gives whether the collection `name` has an element.
    #[must_use]
    pub fn not_empty(self, declaration: &str, name: &'static str) -> Self {
        self.method(declaration, move |this, _| {
            collection::is_empty(&this.get(name)?).map(|is_empty| (!is_empty).into())
        })
    }

    /// A method that gives whether the collection `name` has its argument.
    #[must_use]
    pub fn contains(self, declaration: &str, name: &'static str) -> Self {
        self.method(declaration, move |this, args| {
            this.get(name)?.call("contains", &[&args[0]])
        })
    }

    /// The same method with another name: `use Trait { $name as $alias; }`.
    /// The alias can have a visibility before it, such as `private foo`.
    #[must_use]
    pub fn alias(mut self, name: &str, alias: &str) -> Self {
        let found = self
            .methods
            .iter()
            .chain(&self.of_traits.methods)
            .find(|(signature, _)| signature.0.name.eq_ignore_ascii_case(name))
            .cloned();
        if let Some((mut signature, body)) = found {
            match alias.split_once(' ') {
                Some(("private", alias)) => {
                    signature.0.visibility = Visibility::Private;
                    alias.clone_into(&mut signature.0.name);
                }
                Some(("protected", alias)) => {
                    signature.0.visibility = Visibility::Protected;
                    alias.clone_into(&mut signature.0.name);
                }
                _ => alias.clone_into(&mut signature.0.name),
            }
            self.of_traits.methods.push((signature, body));
        }
        self
    }

    /// An attribute of the class (`""`), of a property (`$name`), of a
    /// method (`name`) or of a parameter (`name($parameter)`). An argument
    /// without a name has its position.
    #[must_use]
    pub fn attribute(mut self, member: &str, name: &str, arguments: &[(&str, Value)]) -> Self {
        self.attributes.push(Attribute {
            member: member.to_owned(),
            name: name.to_owned(),
            arguments: arguments
                .iter()
                .map(|(key, value)| ((*key).to_owned(), value.clone()))
                .collect(),
        });
        self
    }

    /// Adds the class to the tables of the ports.
    pub fn register(self) {
        self.with_members_of_traits().register_members();
    }

    fn register_members(self) {
        attributes::add(&self.name, self.parent.as_deref(), &self.attributes);
        property_types::add(&self.name, self.parent.as_deref(), &self.properties);
        self.register_reflection();
        for (signature, body) in &self.methods {
            let body = checked(&self.name, signature.0.clone(), Arc::clone(body));
            let of_listener = Arc::clone(&body);
            register_method(
                &self.name,
                &signature.0.name,
                method(move |this, call| {
                    let this = Value::Object(Arc::clone(this));
                    match call.event {
                        Some(event) => body(&this, &[event::value_of(event)]),
                        None => body(&this, call.arguments),
                    }
                }),
            );
            if signature.0.is_static() {
                let (class, name) = (self.name.clone(), signature.0.name.clone());
                class_table::declare_static_method(&self.name, &signature.0.name, move |given| {
                    call_static(&class, &name, &given.iter().collect::<Vec<_>>())
                });
            }
            register_listener_method(
                &self.name,
                &signature.0.name,
                Arc::new(move |this, entity, event| {
                    let entity = Value::Object(Arc::clone(entity));
                    let arguments = [entity, event::value_of(event)];
                    of_listener(&Value::Object(Arc::clone(this)), &arguments).map(drop)
                }),
            );
        }
        let constructor = self
            .methods
            .iter()
            .find(|(signature, _)| signature.0.name == "__construct");
        let signatures = self.methods.iter().map(|(signature, _)| signature);
        for (signature, _) in &self.methods {
            self.register_choices(signature);
        }
        service::add(
            &self.name,
            constructor.map(|(signature, _)| signature),
            signatures.filter(|signature| signature.0.is_static()),
        );
        class_table::declare_class(self.class_info());
        let parents = self.parent.iter().chain(&self.interfaces);
        constants::declare(
            &self.name,
            &parents.map(String::as_str).collect::<Vec<_>>(),
            &[],
        );
        if self.parent.as_deref() == Some(symfony_validator::constraint::CLASS) {
            validation::register(&self.name, constructor.map(|(signature, _)| signature));
        }
        if self.parent.as_deref() == Some(validation::VALIDATOR) {
            validation::register_validator(&self.name);
        }
        if !self.is_abstract {
            unserialize::declare(&self.name);
        }
        // The forms clone and make objects with the ORM.
        entity_classes::declare(&self.name);
        let name = self.name.clone();
        symfony_form::php::register_constructor(&self.name, move |arguments| {
            construct_object(&name, arguments)
        });
    }

    /// Lets a `Choice` constraint call a method without arguments, such as
    /// `callback: getTypes`.
    fn register_choices(&self, signature: &Signature) {
        let method = &signature.0;
        if method.visibility != Visibility::Public || method.number_of_required_parameters() > 0 {
            return;
        }
        let (class, name) = (self.name.clone(), method.name.clone());
        choice::register_method(&self.name, &method.name, move |this| {
            let result = match this {
                Value::Null => call_static(&class, &name, &[]),
                this => this.call(&name, &[]),
            };
            result.map_err(ValidatorError::php)
        });
    }

    /// The class for persistence and the ORM.
    fn register_reflection(&self) {
        use php_reflection::{ClassInfo, MethodInfo, PropertyInfo};
        let mut info = ClassInfo::class(&self.name);
        if self.is_abstract {
            info = info.abstract_class();
        }
        if let Some(parent) = &self.parent {
            info = info.extends(parent);
        }
        for interface in &self.interfaces {
            // One that the table has already stays as it is.
            php_reflection::register_class(ClassInfo::interface(interface));
            info = info.implements(interface);
        }
        for property in &self.properties {
            let mut member = match &property.kind {
                Some(kind) => {
                    let allows_null =
                        kind.starts_with('?') || kind.contains("null") || kind == "mixed";
                    PropertyInfo::typed(&property.name, kind.trim_start_matches('?'), allows_null)
                }
                None => PropertyInfo::new(&property.name),
            };
            member = match &property.default {
                Some(default) => member.default_value(default.clone()),
                None => member.no_default(),
            };
            if property.is_readonly {
                member = member.readonly();
            }
            info = info.property(member.visibility(visibility(property.visibility)));
        }
        for (signature, _) in &self.methods {
            let mut member = MethodInfo::new(&signature.0.name)
                .visibility(visibility(signature.0.visibility))
                .required_parameters(signature.0.number_of_required_parameters());
            if signature.0.is_static() {
                member = member.static_method();
            }
            info = info.method(member);
        }
        php_reflection::register_class(info);
    }

    /// The class for the property accessor, the forms, the validator and the
    /// serializer.
    fn class_info(&self) -> ClassInfo {
        let mut info = ClassInfo::new(&self.name);
        for interface in &self.interfaces {
            if !class_table::exists(interface) {
                class_table::declare_interface(interface, &[]);
            }
            info = info.implements(interface);
        }
        if let Some(parent) = &self.parent {
            info = match class_table::get(parent) {
                Some(parent) => info.extends(&parent.info),
                None => info.extends_name(parent),
            };
        }
        for property in &self.properties {
            let mut member = PropertyInfo::new(&property.name);
            member.visibility = property.visibility;
            if property.is_readonly {
                member.kind = PropertyKind::Readonly;
            }
            if let Some(kind) = &property.kind {
                member = member.typed(kind);
            }
            member.default.clone_from(&property.default);
            info = info.property(member);
        }
        for (signature, _) in &self.methods {
            info = info.method(signature.0.clone());
        }
        info
    }
}

const fn visibility(visibility: Visibility) -> php_reflection::Visibility {
    match visibility {
        Visibility::Public => php_reflection::Visibility::Public,
        Visibility::Protected => php_reflection::Visibility::Protected,
        Visibility::Private => php_reflection::Visibility::Private,
    }
}

/// A PHP closure of `class` with the declaration of its parameters, such as
/// `(string $name, ?string $value = null): string`, which Twig reads. The
/// names of classes are full names.
pub fn declared_closure(
    class: &str,
    declaration: &str,
    body: impl Fn(&[Value]) -> Outcome + Send + Sync + 'static,
) -> Value {
    let is_strict = mode::is_strict();
    let text = format!("{{closure}}{declaration}");
    let Signature(function) = Signature::parse(&text, &Names::default());
    let body = checked(
        class,
        function.clone(),
        Arc::new(move |_, arguments| mode::run(is_strict, || body(arguments))),
    );
    let closure = Closure::throwing(move |arguments| body(&Value::Null, arguments));
    Value::Object(Arc::new(closure.with_reflection(function)))
}

/// The body of a method in a file without strict types. PHP converts the
/// scalar that it returns; a value that stays wrong is for [`checked`].
fn coercive(class: &str, kind: Option<Type>, body: Body) -> Body {
    let class = class.to_owned();
    Arc::new(move |this, arguments| {
        let result = mode::run(false, || body(this, arguments))?;
        let Some(kind) = &kind else {
            return Ok(result);
        };
        let scope = Scope {
            declaring_class: &class,
            parent_class: None,
            called_class: this.as_object().map_or(&class, |this| this.class()),
        };
        match mode::pass(false, kind, &result, scope) {
            Err(Ok(thrown)) => Err(thrown),
            converted => Ok(converted.unwrap_or(result)),
        }
    })
}

/// The body with what PHP does before it: it counts the arguments, looks at
/// their types and adds the values of those that are not given.
fn checked(class: &str, method: MethodInfo, body: Body) -> Body {
    let class = class.to_owned();
    Arc::new(move |this, arguments| {
        let is_strict = mode::of_caller();
        let required = method.number_of_required_parameters();
        if arguments.len() < required {
            return Err(too_few(&class, &method, arguments.len()));
        }
        let scope = Scope {
            declaring_class: &class,
            parent_class: None,
            called_class: this.as_object().map_or(&class, |this| this.class()),
        };
        let mut passed = Vec::with_capacity(method.parameters.len().max(arguments.len()));
        for (index, argument) in arguments.iter().enumerate() {
            let parameter = method.parameters.get(index).or_else(|| {
                let last = method.parameters.last();
                last.filter(|last| last.kind == ParameterKind::Variadic)
            });
            let Some(kind) = parameter.and_then(|parameter| parameter.ty.as_ref()) else {
                passed.push(argument.clone());
                continue;
            };
            let value = mode::pass(is_strict, kind, argument, scope).map_err(|refused| {
                refused.unwrap_or_else(|_| {
                    let name = parameter.map_or("", |parameter| &parameter.name);
                    Thrown::new(
                        "TypeError",
                        format!(
                            "{class}::{}(): Argument #{} (${name}) must be of type {}, {} given",
                            method.name,
                            index + 1,
                            kind.for_messages(scope),
                            argument.value_name(),
                        ),
                        0,
                    )
                })
            })?;
            passed.push(value);
        }
        for parameter in method.parameters.iter().skip(arguments.len()) {
            if parameter.kind == ParameterKind::Optional {
                passed.push(parameter.default.clone().unwrap_or(Value::Null));
            }
        }
        let result = mode::run(true, || body(this, &passed))?;
        match &method.return_type {
            Some(Type::Named(name)) if name == "void" => Ok(Value::Null),
            // A generator is given as the list of its values.
            Some(Type::Named(name)) if name == "Generator" && matches!(result, Value::Array(_)) => {
                Ok(result)
            }
            Some(kind) => types::check_strict(kind, &result, scope).map_err(|_| {
                Thrown::new(
                    "TypeError",
                    format!(
                        "{class}::{}(): Return value must be of type {}, {} returned",
                        method.name,
                        kind.for_messages(scope),
                        result.value_name(),
                    ),
                    0,
                )
            }),
            None => Ok(result),
        }
    })
}

fn too_few(class: &str, method: &MethodInfo, given: usize) -> Thrown {
    let required = method.number_of_required_parameters();
    let limit = if required == method.parameters.len() {
        "exactly"
    } else {
        "at least"
    };
    Thrown::new(
        "ArgumentCountError",
        format!(
            "Too few arguments to function {class}::{}(), {given} passed and {limit} {required} expected",
            method.name,
        ),
        0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construct;

    fn nested(class: Class) -> Class {
        class.property("public $n1 = 1")
    }

    fn first(class: Class) -> Class {
        class.uses(nested).property("public $a1 = 1")
    }

    fn second(class: Class) -> Class {
        class.property("public $b1 = 1")
    }

    /// PHP 8.5 puts the properties of a class before those of its traits.
    /// Code with `declare(strict_types=1)` converts nothing; Twig and the
    /// component that calls a method by name does.
    #[test]
    fn the_caller_decides_if_a_scalar_is_converted() {
        Class::new("TestStrict")
            .method("echo(int $number): int", |_, arguments| {
                Ok(arguments[0].clone())
            })
            .register();
        let object = construct("TestStrict", &[]).expect("an object");
        let text = Value::from("5");

        let of_strict = object.call("echo", &[&text]).expect_err("a type error");
        let object = object.as_object().expect("an object");
        let of_component = object.call_method("echo", &[text]).expect("a method");

        assert_eq!(
            of_strict.message.to_string_lossy(),
            "TestStrict::echo(): Argument #1 ($number) must be of type int, string given"
        );
        assert!(of_component.expect("a number").identical(&5.into()));
    }

    #[test]
    fn own_properties_are_before_those_of_traits() {
        Class::new("TestTraitOrder")
            .uses(first)
            .uses(second)
            .property("public $c1 = 1")
            .property("public $b1 = 1")
            .property("public $c2 = 1")
            .register();
        let object = construct("TestTraitOrder", &[]).expect("an object");
        let properties = object.as_object().expect("an object").properties();
        let names: Vec<String> = properties
            .iter()
            .map(|(name, _)| name.to_value().text().expect("a name"))
            .collect();
        assert_eq!(names, ["c1", "b1", "c2", "a1", "n1"]);
    }
}
