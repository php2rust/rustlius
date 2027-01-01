//! `CoreExtension`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Factory/CoreExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Factory\CoreExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Factory\ExtensionInterface"])
        .import(&[r"Knp\Menu\ItemInterface"])
        .method("buildOptions(array $options): array", build_options)
        .method(
            "buildItem(ItemInterface $item, array $options): void",
            build_item,
        )
        .method(
            "private buildExtras(ItemInterface $item, array $options): void",
            build_extras,
        )
        .register();
}

/// `buildOptions()`.
fn build_options(_: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    php::array_merge(&[
        &Value::from(
            php_array!["uri" => Value::Null, "label" => Value::Null, "attributes" => Value::from(PhpArray::new()), "linkAttributes" => Value::from(PhpArray::new()), "childrenAttributes" => Value::from(PhpArray::new()), "labelAttributes" => Value::from(PhpArray::new()), "extras" => Value::from(PhpArray::new()), "current" => Value::Null, "display" => true, "displayChildren" => true],
        ),
        options,
    ])
}

/// `buildItem()`.
fn build_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    item.call("setUri", &[&options.item(&Value::from("uri"))?])?
        .call("setLabel", &[&options.item(&Value::from("label"))?])?
        .call(
            "setAttributes",
            &[&options.item(&Value::from("attributes"))?],
        )?
        .call(
            "setLinkAttributes",
            &[&options.item(&Value::from("linkAttributes"))?],
        )?
        .call(
            "setChildrenAttributes",
            &[&options.item(&Value::from("childrenAttributes"))?],
        )?
        .call(
            "setLabelAttributes",
            &[&options.item(&Value::from("labelAttributes"))?],
        )?
        .call("setCurrent", &[&options.item(&Value::from("current"))?])?
        .call("setDisplay", &[&options.item(&Value::from("display"))?])?
        .call(
            "setDisplayChildren",
            &[&options.item(&Value::from("displayChildren"))?],
        )?;
    this.call("buildExtras", &[item, options])?;
    Ok(Value::Null)
}

/// `buildExtras()`.
fn build_extras(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let options = &args[1];
    if options.item(&Value::from("extras"))?.is_truthy() {
        for (key, value) in options.item(&Value::from("extras"))?.pairs()? {
            item.call("setExtra", &[&key, &value])?;
        }
    }
    Ok(Value::Null)
}
