//! The sorts that ask a function of the program.

use std::cmp::Ordering;

use php2rs_compatibility_tools::intl::zend_sort;
use php2rs_compatibility_tools::value::{PhpArray, Value, ops};

use super::{argument, array};
use crate::{Outcome, Php};

/// The entries in the order that PHP's `usort()` gives them: `compare` is
/// what the function of the program answers for two entries.
///
/// It is PHP's own algorithm, because the function can contradict itself.
/// For example, many functions answer -1 for two equal values, in both
/// directions. The sorts of Rust can panic on such a function.
///
/// # Errors
///
/// What `compare` throws.
pub fn sort_by_function<T>(
    entries: Vec<T>,
    mut compare: impl FnMut(&T, &T) -> Outcome,
) -> Outcome<Vec<T>> {
    let mut failure = None;
    let mut numbered: Vec<(usize, T)> = entries.into_iter().enumerate().collect();
    zend_sort(&mut numbered, |(first, a), (second, b)| {
        if failure.is_some() {
            return Ordering::Equal;
        }
        match order(a, b, &mut compare) {
            // equal entries keep their order
            Ok(order) => order.then(first.cmp(second)),
            Err(thrown) => {
                failure = Some(thrown);
                Ordering::Equal
            }
        }
    });
    failure.map_or_else(
        || Ok(numbered.into_iter().map(|(_, entry)| entry).collect()),
        Err,
    )
}

fn order<T>(a: &T, b: &T, compare: &mut impl FnMut(&T, &T) -> Outcome) -> Outcome<Ordering> {
    let answer = compare(a, b)?;
    // A function that answers `$a > $b` says `false` for "equal" and for
    // "less": PHP asks it the other way around.
    if matches!(answer, Value::Bool(false)) && compare(b, a)?.is_truthy() {
        return Ok(Ordering::Less);
    }
    Ok(ops::to_int(&answer).cmp(&0))
}

/// `usort($list, $function)`.
///
/// # Errors
///
/// What the function throws.
pub fn usort(list: &mut Value, arguments: &[&Value]) -> Outcome {
    let values = array(&[&*list], 0).values().cloned().collect();
    let sorted = sort_by_function(values, |a, b| argument(arguments, 0).run(&[a, b]))?;
    *list = PhpArray::list(sorted).into();
    Ok(true.into())
}
