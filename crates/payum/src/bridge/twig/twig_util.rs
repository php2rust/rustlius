//! `TwigUtil`.
//!
//! Upstream: payum/core/Payum/Core/Bridge/Twig/TwigUtil.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Bridge\Twig\TwigUtil";

thread_local! {
    /// `static::$storage`: the loader that each environment already has.
    static LOADERS: Value = construct("WeakMap", &[]).unwrap_or_default();
}

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Twig\Environment"])
        .method(
            "static registerPaths(Environment $twig, array $paths)",
            register_paths,
        )
        .register();
}

/// `registerPaths()`.
fn register_paths(_: &Value, args: &[Value]) -> Outcome {
    let twig = &args[0];
    let paths = &args[1];
    let storage = LOADERS.with(Value::clone);
    let payum_loader = if twig.is_truthy() && storage.has_item(twig)? {
        storage.item(twig)?
    } else {
        construct(r"Twig\Loader\FilesystemLoader", &[])?
    };
    for (namespace, path) in paths.pairs()? {
        payum_loader.call("addPath", &[&path, &namespace])?;
    }
    if loose(&Value::from(false), &Value::from(storage.has_item(twig)?)) {
        let current_loader = twig.call("getLoader", &[])?;
        if current_loader.is_a(r"Twig\Loader\ChainLoader") {
            current_loader.call("addLoader", &[&payum_loader])?;
        } else {
            twig.call(
                "setLoader",
                &[&construct(
                    r"Twig\Loader\ChainLoader",
                    &[&Value::from(php_array![
                        current_loader.clone(),
                        payum_loader.clone()
                    ])],
                )?],
            )?;
        }
        storage.call("offsetSet", &[twig, &payum_loader])?;
    }
    Ok(Value::Null)
}
