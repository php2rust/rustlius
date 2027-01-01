//! `Matcher`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Matcher/Matcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Matcher\Matcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Matcher\MatcherInterface"])
        .import(&[r"Knp\Menu\ItemInterface", "WeakMap"])
        .property("private WeakMap $cache")
        .property("private iterable $voters")
        .method("__construct(iterable $voters = [])", constructor)
        .method("isCurrent(ItemInterface $item): bool", is_current)
        .method(
            "isAncestor(ItemInterface $item, ?int $depth = null): bool",
            is_ancestor,
        )
        .method("clear(): void", clear)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let voters = &args[0];
    this.set("voters", voters.clone())?;
    this.set("cache", construct("WeakMap", &[])?)?;
    Ok(Value::Null)
}

/// `isCurrent()`.
fn is_current(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut current = item.call("isCurrent", &[])?;
    if !current.is_null() {
        return Ok(current);
    }
    if this
        .get("cache")?
        .call("offsetExists", &[item])?
        .is_truthy()
    {
        return this.get("cache")?.item(item);
    }
    for (_, voter) in this.get("voters")?.pairs()? {
        current = voter.call("matchItem", &[item])?;
        if !current.is_null() {
            break;
        }
    }
    current = Value::from(current.is_truthy());
    this.assign_item("cache", &[Some(item.clone())], current.clone())?;
    Ok(current)
}

/// `isAncestor()`.
fn is_ancestor(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let depth = &args[1];
    if same(&Value::from(0), depth) {
        return Ok(Value::from(false));
    }
    let child_depth = if depth.is_null() {
        Value::Null
    } else {
        ops::sub(depth, &Value::from(1))?
    };
    for (_, child) in item.call("getChildren", &[])?.pairs()? {
        if this.call("isCurrent", &[&child])?.is_truthy()
            || this
                .call("isAncestor", &[&child, &child_depth])?
                .is_truthy()
        {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `clear()`.
fn clear(this: &Value, _: &[Value]) -> Outcome {
    this.set("cache", construct("WeakMap", &[])?)?;
    Ok(Value::Null)
}
