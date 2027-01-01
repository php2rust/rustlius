//! `RegexVoter`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Matcher/Voter/RegexVoter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Matcher\Voter\RegexVoter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Matcher\Voter\VoterInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .property("private ?string $regexp")
        .method("__construct(?string $regexp)", constructor)
        .method("matchItem(ItemInterface $item): ?bool", match_item)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("regexp", args[0].clone())?;
    Ok(Value::Null)
}

/// `matchItem()`.
fn match_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    if this.get("regexp")?.is_null() || item.call("getUri", &[])?.is_null() {
        return Ok(Value::Null);
    }
    if php::preg_match(&[&this.get("regexp")?, &item.call("getUri", &[])?])?.is_truthy() {
        return Ok(Value::from(true));
    }
    Ok(Value::Null)
}
