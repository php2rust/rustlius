//! The attributes of a file as elements of an array: `file_size` is the
//! property `$fileSize`.
//!
//! Upstream: league/flysystem src/ProxyArrayAccessToProperties.php

use php_class::prelude::*;

/// Adds the methods of `ArrayAccess`.
pub(crate) fn proxy_array_access(class: Class) -> Class {
    class
        .method("offsetExists($offset): bool", |this, args| {
            let name = property(&args[0].text()?);
            Ok(this.get(&name).is_ok_and(|value| !value.is_null()).into())
        })
        .method("offsetGet($offset)", |this, args| {
            this.get(&property(&args[0].text()?))
        })
        .method("offsetSet($offset, $value): void", |_, _| Err(refused()))
        .method("offsetUnset($offset): void", |_, _| Err(refused()))
}

fn property(offset: &str) -> String {
    let mut words = offset.split('_');
    let first = words.next().unwrap_or_default().to_owned();
    words.fold(first, |name, word| {
        let (start, rest) = word.split_at(word.chars().next().map_or(0, char::len_utf8));
        name + &start.to_ascii_uppercase() + rest
    })
}

fn refused() -> Thrown {
    Thrown::new("RuntimeException", "Properties can not be manipulated", 0)
}
