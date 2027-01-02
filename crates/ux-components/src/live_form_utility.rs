//! `LiveFormUtility`: its static methods, for the trait of a component with
//! a form.
//!
//! Upstream: symfony/ux-live-component src/Util/LiveFormUtility.php

use php_class::{Outcome, register_static_method};
use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_form::form_view::view_of;
use symfony_ux_live_component::util::live_form_utility;

const CLASS: &str = r"Symfony\UX\LiveComponent\Util\LiveFormUtility";

/// The array that an argument is; an empty array for another value.
fn array(arguments: &[&Value], index: usize) -> PhpArray {
    arguments
        .get(index)
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default()
}

/// Makes the methods known to `call_static()`.
pub fn register() {
    register_static_method(CLASS, "removePathsNotInData", remove_paths_not_in_data);
    register_static_method(CLASS, "countValues", count_values);
    register_static_method(
        CLASS,
        "doesFormContainAnyErrors",
        does_form_contain_any_errors,
    );
}

fn remove_paths_not_in_data(arguments: &[&Value]) -> Outcome {
    let paths: Vec<String> = array(arguments, 0)
        .values()
        .filter_map(Value::to_php_string)
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    let kept = live_form_utility::remove_paths_not_in_data(&paths, &array(arguments, 1));
    Ok(PhpArray::list(kept.into_iter().map(Value::from)).into())
}

fn count_values(arguments: &[&Value]) -> Outcome {
    let count = live_form_utility::count_values(&array(arguments, 0));
    Ok(Value::Int(i64::try_from(count).unwrap_or(i64::MAX)))
}

fn does_form_contain_any_errors(arguments: &[&Value]) -> Outcome {
    let view = arguments.first().and_then(|value| view_of(value));
    Ok(Value::Bool(view.is_some_and(|view| {
        live_form_utility::does_form_contain_any_errors(&view)
    })))
}
