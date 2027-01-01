//! Reads the PHP declarations of methods and properties. A class in a type is
//! named as in PHP: `Foo` is an imported class, or else one in the namespace
//! of the class that has the declaration, and `\Foo\Bar` is a full name.

use php2rs_compatibility_tools::value::reflection::{MethodInfo, ParameterInfo, Visibility};
use php2rs_compatibility_tools::value::{PhpArray, Value};

/// A declared method, such as `getTranslation(?string $locale = null): Foo`.
#[derive(Clone, Debug)]
pub struct Signature(pub(crate) MethodInfo);

/// A declared property, such as `protected ?string $code = null`.
#[derive(Clone, Debug)]
pub struct Property {
    pub(crate) name: String,
    pub(crate) kind: Option<String>,
    /// `None` for a property with a type that has no value yet.
    pub(crate) default: Option<Value>,
    pub(crate) visibility: Visibility,
    pub(crate) is_readonly: bool,
}

/// The words before a name, with what they mean.
#[expect(clippy::struct_excessive_bools, reason = "one for each word of PHP")]
struct Modifiers<'a> {
    visibility: Visibility,
    is_static: bool,
    is_readonly: bool,
    rest: &'a str,
}

fn modifiers(mut text: &str) -> Modifiers<'_> {
    let mut modifiers = Modifiers {
        visibility: Visibility::Public,
        is_static: false,
        is_readonly: false,
        rest: "",
    };
    loop {
        text = text.trim_start();
        let (word, rest) = text.split_once(' ').unwrap_or((text, ""));
        match word {
            "public" => {}
            "protected" => modifiers.visibility = Visibility::Protected,
            "private" => modifiers.visibility = Visibility::Private,
            "static" => modifiers.is_static = true,
            "readonly" => modifiers.is_readonly = true,
            _ => break,
        }
        text = rest;
    }
    modifiers.rest = text;
    modifiers
}

/// The value of a PHP literal: a number, a text in single quotes, `true`,
/// `false`, `null` or a list of them.
fn literal(text: &str) -> Value {
    let text = text.trim();
    match text {
        "true" => true.into(),
        "false" => false.into(),
        "null" => Value::Null,
        "[]" => PhpArray::new().into(),
        _ if text.starts_with('[') && text.ends_with(']') => {
            PhpArray::list(text[1..text.len() - 1].split(',').map(literal)).into()
        }
        _ => {
            if let Some(text) = text
                .strip_prefix('\'')
                .and_then(|text| text.strip_suffix('\''))
            {
                Value::from(text)
            } else if let Ok(number) = text.parse::<i64>() {
                number.into()
            } else {
                text.parse::<f64>()
                    .map_or_else(|_| text.into(), Value::from)
            }
        }
    }
}

/// The namespace of a class and the classes that it imports.
#[derive(Clone, Debug, Default)]
pub struct Names {
    pub(crate) namespace: String,
    pub(crate) imports: Vec<String>,
}

impl Names {
    fn full(&self, name: &str) -> String {
        if name.is_empty() || BUILTIN.contains(&name) {
            return name.to_owned();
        }
        let imported = self
            .imports
            .iter()
            .find(|class| class.rsplit('\\').next() == Some(name));
        match imported {
            Some(class) => class.clone(),
            None if self.namespace.is_empty() => name.to_owned(),
            None => format!("{}\\{name}", self.namespace),
        }
    }
}

/// The names of types that are not classes.
const BUILTIN: [&str; 17] = [
    "array", "bool", "callable", "false", "float", "int", "iterable", "mixed", "never", "null",
    "object", "parent", "self", "static", "string", "true", "void",
];

/// A type with the full names of its classes.
fn resolve(kind: &str, names: &Names) -> String {
    let mut full = String::new();
    for part in kind.split_inclusive(['?', '|', '&', '(', ')']) {
        let name = part.trim_end_matches(['?', '|', '&', '(', ')']);
        if let Some(name) = name.strip_prefix('\\') {
            full.push_str(name);
        } else {
            full.push_str(&names.full(name));
        }
        full.push_str(&part[name_length(part)..]);
    }
    full
}

fn name_length(part: &str) -> usize {
    part.trim_end_matches(['?', '|', '&', '(', ')']).len()
}

/// `$type $name = $default`.
fn variable(text: &str, names: &Names) -> (Option<String>, String, Option<Value>) {
    let (declared, default) = match text.split_once('=') {
        Some((declared, default)) => (declared, Some(literal(default))),
        None => (text, None),
    };
    let (kind, name) = declared.split_once('$').unwrap_or(("", declared));
    let kind = kind.trim().trim_end_matches("...").trim_end();
    (
        (!kind.is_empty()).then(|| resolve(kind, names)),
        name.trim().to_owned(),
        default,
    )
}

fn parameter(text: &str, names: &Names) -> ParameterInfo {
    let (kind, name, default) = variable(text, names);
    let mut info = ParameterInfo::new(&name);
    if let Some(kind) = &kind {
        info = info.typed(kind);
    }
    if text.contains("...") {
        return info.variadic();
    }
    match default {
        Some(default) => info.optional(default),
        None => info,
    }
}

impl Signature {
    /// Reads a declaration: modifiers, the name, the parameters and the type
    /// of the result.
    pub fn parse(text: &str, names: &Names) -> Self {
        let modifiers = modifiers(text);
        let (name, rest) = modifiers
            .rest
            .split_once('(')
            .unwrap_or((modifiers.rest, ""));
        let (parameters, result) = rest.rsplit_once(')').unwrap_or((rest, ""));
        let mut info = MethodInfo::new(name.trim()).visibility(modifiers.visibility);
        if modifiers.is_static {
            info = info.static_();
        }
        for text in parameters.split(',').filter(|text| !text.trim().is_empty()) {
            info = info.parameter(parameter(text, names));
        }
        let result = result.trim_start_matches([':', ' ']);
        if !result.is_empty() {
            info = info.returns(&resolve(result, names));
        }
        Self(info)
    }
}

impl Property {
    /// Reads a declaration: modifiers, the type, the name and the value.
    pub fn parse(text: &str, names: &Names) -> Self {
        let modifiers = modifiers(text);
        let (kind, name, default) = variable(modifiers.rest, names);
        // A property without a type starts with `null`.
        let default = default.or_else(|| kind.is_none().then_some(Value::Null));
        Self {
            name,
            kind,
            default,
            visibility: modifiers.visibility,
            is_readonly: modifiers.is_readonly,
        }
    }
}
