//! `ChainProvider`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Provider/ChainProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Provider\ChainProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Provider\GridProviderInterface"])
        .import(&[r"Sylius\Component\Grid\Definition\Grid"])
        .property("private iterable $providers")
        .setter("__construct(iterable $providers)", "providers")
        .method("get(string $code): Grid", get)
        .register();
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let code = &args[0];
    for (_, provider) in this.get("providers")?.pairs()? {
        match php::attempt(|| provider.call("get", &[code])) {
            Ok(value) => return Ok(value),
            Err(thrown)
                if php::is_thrown(
                    &thrown,
                    &[r"Sylius\Component\Grid\Exception\UndefinedGridException"],
                ) => {}
            Err(thrown) => return Err(thrown),
        }
    }
    Err(php::exception(
        r"Sylius\Component\Grid\Exception\UndefinedGridException",
        &[code],
    )?)
}
