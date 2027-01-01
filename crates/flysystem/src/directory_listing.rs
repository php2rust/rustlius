//! `DirectoryListing`.
//!
//! Upstream: league/flysystem/src/DirectoryListing.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"League\Flysystem\DirectoryListing";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&["IteratorAggregate", "Traversable"])
        .import(&["Traversable"])
        .property("private iterable $listing")
        .method("__construct(iterable $listing)", constructor)
        .method("filter(callable $filter): DirectoryListing", filter)
        .method("map(callable $mapper): DirectoryListing", map)
        .method("sortByPath(): DirectoryListing", sort_by_path)
        .method("getIterator(): Traversable", get_iterator)
        .method("toArray(): array", to_array)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("listing", args[0].clone())?;
    Ok(Value::Null)
}

/// `filter()`.
fn filter(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let generator = ({
        let filter = filter.clone();
        php::closure(move |args| {
            let listing = &args[0];
            let mut items = PhpArray::new();
            for (_, item) in listing.pairs()? {
                if filter.run(&[&item])?.is_truthy() {
                    items.push(item).ok();
                }
            }
            Ok(items.into())
        })
    })
    .run(&[&this.get("listing")?])?;
    construct(r"League\Flysystem\DirectoryListing", &[&generator])
}

/// `map()`.
fn map(this: &Value, args: &[Value]) -> Outcome {
    let mapper = &args[0];
    let generator = ({
        let mapper = mapper.clone();
        php::closure(move |args| {
            let listing = &args[0];
            let mut items = PhpArray::new();
            for (_, item) in listing.pairs()? {
                items.push(mapper.run(&[&item])?).ok();
            }
            Ok(items.into())
        })
    })
    .run(&[&this.get("listing")?])?;
    construct(r"League\Flysystem\DirectoryListing", &[&generator])
}

/// `sortByPath()`.
fn sort_by_path(this: &Value, _: &[Value]) -> Outcome {
    let mut listing = this.call("toArray", &[])?;
    php::usort(
        &mut listing,
        &[&php::closure(move |args| {
            let a = &args[0];
            let b = &args[1];
            Ok(Value::from(ops::spaceship(
                &a.call("path", &[])?,
                &b.call("path", &[])?,
            )))
        })],
    )?;
    construct(r"League\Flysystem\DirectoryListing", &[&listing])
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    Ok(if this.get("listing")?.is_a("Traversable") {
        this.get("listing")?
    } else {
        construct("ArrayIterator", &[&this.get("listing")?])?
    })
}

/// `toArray()`.
fn to_array(this: &Value, _: &[Value]) -> Outcome {
    let listing = this.get("listing")?;
    if listing.is_a("Traversable") {
        let items = php::iterator_to_array(&[&listing])?;
        return php::array_values(&[&items]);
    }
    Ok(listing)
}
