//! `declare(strict_types=...)`: whether PHP's `TypeError` is the answer to a
//! scalar of another type, or PHP converts the scalar.
//!
//! The mode of the caller counts for the arguments of a method and for a
//! property; the mode of the method itself counts for its result. Twig,
//! Symfony and PHP's own functions call in the coercive mode.

use std::cell::Cell;
use std::thread::LocalKey;

use php2rs_compatibility_tools::value::reflection::types::{self, Mismatch, Scope, Type};
use php2rs_compatibility_tools::value::{Thrown, Value};

thread_local! {
    /// The mode of the file with the method that runs.
    static RUNS: Cell<bool> = const { Cell::new(true) };
    /// The next method is called by code in the strict mode.
    static CALLS: Cell<bool> = const { Cell::new(false) };
}

/// Sets a mode back at the end, also after a panic.
struct Restore(&'static LocalKey<Cell<bool>>, bool);

impl Drop for Restore {
    fn drop(&mut self) {
        self.0.set(self.1);
    }
}

fn with<T>(mode: &'static LocalKey<Cell<bool>>, is_strict: bool, work: impl FnOnce() -> T) -> T {
    let _restore = Restore(mode, mode.replace(is_strict));
    work()
}

/// Whether the code that runs is in the strict mode.
pub fn is_strict() -> bool {
    RUNS.get()
}

/// Runs code of a file with or without strict types.
pub fn run<T>(is_strict: bool, work: impl FnOnce() -> T) -> T {
    with(&RUNS, is_strict, work)
}

/// Calls a method in the mode of the code that runs.
pub fn call<T>(call: impl FnOnce() -> T) -> T {
    with(&CALLS, is_strict(), call)
}

/// The mode of the caller, for the start of a method. What the method calls
/// through the ports gets the coercive mode again.
pub fn of_caller() -> bool {
    CALLS.take()
}

/// The value as a declaration of type `kind` gets it. The error is that of
/// PHP's error handler, or [`Mismatch`] for a value that PHP refuses.
pub fn pass(
    is_strict: bool,
    kind: &Type,
    value: &Value,
    scope: Scope<'_>,
) -> Result<Value, Result<Thrown, Mismatch>> {
    if is_strict {
        types::check_strict(kind, value, scope).map_err(Err)
    } else {
        types::coerce(kind, value, scope)
    }
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::PhpArray;
    use rstest::rstest;

    use crate::{Class, Outcome, Php, Value, construct, php};

    fn declare() {
        Class::new("App\\Strict")
            .property("public ?string $name = null")
            .method(
                "take(?string $name): ?string",
                |_, args| Ok(args[0].clone()),
            )
            .method("call(object $other): ?string", |_, args| {
                args[0].call("take", &[&7.into()])
            })
            .method("set(): void", |this, _| {
                this.set("name", 7).map(|()| Value::Null)
            })
            .method("give(): string", |_, _| Ok(7.into()))
            .register();
        Class::new("App\\Coercive")
            .strict_types(false)
            .uses(|class| class.method("giveOfStrictTrait(): string", |_, _| Ok(7.into())))
            .property("public ?string $name = null")
            .method("call(object $other): ?string", |_, args| {
                args[0].call("take", &[&7.into()])
            })
            .method("callStrict(object $other): ?string", |_, args| {
                args[0].call("call", &[&args[0]])
            })
            .method("closure(object $other): ?string", |_, args| {
                let other = args[0].clone();
                php::closure(move |_| other.call("take", &[&7.into()])).run(&[])
            })
            .method("set(): string", |this, _| {
                this.set("name", 7)?;
                this.get("name")
            })
            .method("give(): string", |_, _| Ok(7.into()))
            .method("giveList(): string", |_, _| Ok(PhpArray::new().into()))
            .register();
    }

    /// What PHP 8.5 gives for the same classes in two files.
    #[rstest]
    #[case::strict_caller("App\\Strict", "call", None)]
    #[case::coercive_caller("App\\Coercive", "call", Some("7"))]
    #[case::strict_caller_inside_a_coercive_one("App\\Coercive", "callStrict", None)]
    #[case::closure_of_a_coercive_method("App\\Coercive", "closure", Some("7"))]
    #[case::strict_result("App\\Strict", "give", None)]
    #[case::coercive_result("App\\Coercive", "give", Some("7"))]
    #[case::result_of_a_strict_trait("App\\Coercive", "giveOfStrictTrait", None)]
    #[case::result_that_php_cannot_convert("App\\Coercive", "giveList", None)]
    #[case::strict_property("App\\Strict", "set", None)]
    #[case::coercive_property("App\\Coercive", "set", Some("7"))]
    fn the_mode_is_that_of_the_file(
        #[case] class: &str,
        #[case] method: &str,
        #[case] expected: Option<&str>,
    ) -> Outcome<()> {
        declare();
        let other = construct("App\\Strict", &[])?;
        let given = construct(class, &[])?.call(method, &[&other]);
        match expected {
            Some(expected) => assert_eq!(given?, Value::from(expected)),
            None => assert_eq!(
                given.map_err(|error| error.class).err().as_deref(),
                Some("TypeError")
            ),
        }
        Ok(())
    }
}
