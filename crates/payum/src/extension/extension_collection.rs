//! `ExtensionCollection`.
//!
//! Upstream: payum/core/Payum/Core/Extension/ExtensionCollection.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Extension\ExtensionCollection";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .property("protected $extensions = []")
        .method(
            "addExtension(ExtensionInterface $extension, $forcePrepend = false)",
            add_extension,
        )
        .method("onPreExecute(Context $context)", on_pre_execute)
        .method("onExecute(Context $context)", on_execute)
        .method("onPostExecute(Context $context)", on_post_execute)
        .register();
}

/// `addExtension()`.
fn add_extension(this: &Value, args: &[Value]) -> Outcome {
    let extension = &args[0];
    let force_prepend = &args[1];
    if force_prepend.is_truthy() {
        {
            let mut list = this.get("extensions")?;
            let result = php::array_unshift(&mut list, &[extension])?;
            this.set("extensions", list)?;
            result
        };
    } else {
        {
            let mut list = this.get("extensions")?;
            let result = php::array_push(&mut list, &[extension])?;
            this.set("extensions", list)?;
            result
        };
    }
    Ok(Value::Null)
}

/// `onPreExecute()`.
fn on_pre_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    for (_, extension) in this.get("extensions")?.pairs()? {
        extension.call("onPreExecute", &[context])?;
    }
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    for (_, extension) in this.get("extensions")?.pairs()? {
        extension.call("onExecute", &[context])?;
    }
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    for (_, extension) in this.get("extensions")?.pairs()? {
        extension.call("onPostExecute", &[context])?;
    }
    Ok(Value::Null)
}
