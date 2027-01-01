//! Gives the constraint classes of the shop to the validator, and those of
//! the validator to the code of the shop.

use php2rs_compatibility_tools::value::args::Parameter;
use php2rs_compatibility_tools::value::reflection::ParameterKind;
use php2rs_compatibility_tools::value::{Object, Value};
use symfony_validator::constraints::arguments::{Arguments, new_constraint};
use symfony_validator::constraints::{NAMESPACE, object_constraint};
use symfony_validator::validator::ConstraintObject;

use crate::Outcome;
use crate::signature::Signature;
use crate::value::construct_object;

/// Lets mapping files name the constraint class `name`.
pub(crate) fn register(name: &str, constructor: Option<&Signature>) {
    let parameters = constructor.map_or_else(
        // Those of `Constraint::__construct()`.
        || {
            let optional = |name| Parameter::optional(name, Value::Null);
            ["options", "groups", "payload"].map(optional).to_vec()
        },
        |signature| {
            let parameters = signature.0.parameters.iter();
            parameters
                .map(|one| match one.kind {
                    ParameterKind::Required => Parameter::required(&one.name),
                    _ => Parameter::optional(&one.name, one.default.clone().unwrap_or_default()),
                })
                .collect()
        },
    );
    let class = name.to_owned();
    object_constraint::register_class(name, parameters, move |arguments| {
        construct_object(&class, arguments).map(|object: Object| Value::Object(object))
    });
}

/// `new $class(...$arguments)` of a constraint of the validator.
pub(crate) fn construct(class: &str, arguments: &[Value]) -> Option<Outcome> {
    class.starts_with(NAMESPACE).then(|| {
        new_constraint(class, Arguments::positional(arguments.iter().cloned()))
            .map(ConstraintObject::value)
            .map_err(|error| error.to_thrown())
    })
}
