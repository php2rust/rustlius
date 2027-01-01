//! `ChannelNotFoundException`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Channel/Context/ChannelNotFoundException.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Channel\Context\ChannelNotFoundException";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends("RuntimeException")
        .import(&["Throwable"])
        .method(
            "__construct(?string $message = null, ?Throwable $previousException = null)",
            constructor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let previous_exception = &args[1];
    this.call_of(
        "RuntimeException",
        "__construct",
        &[
            &match message.clone() {
                Value::Null => {
                    "Channel could not be found! Tip: You can use the Web Debug Toolbar to switch \
                 between channels in development."
                        .into()
                }
                value => value,
            },
            &Value::from(0),
            previous_exception,
        ],
    )?;
    Ok(Value::Null)
}
