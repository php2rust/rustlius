//! `CallbackVoter`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Matcher/Voter/CallbackVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Matcher\Voter\CallbackVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Matcher\Voter\VoterInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .method("matchItem(ItemInterface $item): ?bool", match_item)
        .register();
}

/// `matchItem()`.
fn match_item(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let callback = item.call("getExtra", &[&Value::from("match_callback")])?;
    if callback.is_null() {
        return Ok(Value::Null);
    }
    if !php::is_callable(&[&callback])?.is_truthy() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Extra \"match_callback\" must be callable.")],
        )?);
    }
    callback.run(&[])
}
