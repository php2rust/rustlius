//! `MenuRuntimeExtension`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Twig/MenuRuntimeExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Twig\MenuRuntimeExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Twig\Extension\RuntimeExtensionInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Knp\Menu\Matcher\MatcherInterface",
            r"Knp\Menu\Util\MenuManipulator",
        ])
        .property("private readonly Helper $helper")
        .property("private readonly ?MatcherInterface $matcher")
        .property("private readonly ?MenuManipulator $menuManipulator")
        .method(
            "__construct(\
                 Helper $helper, ?MatcherInterface $matcher = null, ?MenuManipulator \
                 $menuManipulator = null)",
            constructor,
        )
        .method(
            "get(\
                 ItemInterface|string $menu, array $path = [], array $options = []): \
                 ItemInterface",
            get,
        )
        .method(
            "render(\
                 array|ItemInterface|string $menu, array $options = [], ?string $renderer = \
                 null): string",
            render,
        )
        .method(
            "getBreadcrumbsArray(\
                 array|ItemInterface|string $menu, array|string|null $subItem = null): array",
            get_breadcrumbs_array,
        )
        .method(
            "getCurrentItem(ItemInterface|string $menu): ItemInterface",
            get_current_item,
        )
        .method(
            "pathAsString(ItemInterface $menu, string $separator = ' > '): string",
            path_as_string,
        )
        .method("isCurrent(ItemInterface $item): bool", is_current)
        .method(
            "isAncestor(ItemInterface $item, ?int $depth = null): bool",
            is_ancestor,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("helper", args[0].clone())?;
    this.set("matcher", args[1].clone())?;
    this.set("menuManipulator", args[2].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let path = &args[1];
    let options = &args[2];
    this.get("helper")?.call("get", &[menu, path, options])
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let options = &args[1];
    let renderer = &args[2];
    this.get("helper")?
        .call("render", &[menu, options, renderer])
}

/// `getBreadcrumbsArray()`.
fn get_breadcrumbs_array(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let sub_item = &args[1];
    this.get("helper")?
        .call("getBreadcrumbsArray", &[menu, sub_item])
}

/// `getCurrentItem()`.
fn get_current_item(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let root_item = this.call("get", &[menu])?;
    let mut current_item = this.get("helper")?.call("getCurrentItem", &[&root_item])?;
    if current_item.is_null() {
        current_item = root_item.clone();
    }
    Ok(current_item)
}

/// `pathAsString()`.
fn path_as_string(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let separator = &args[1];
    if this.get("menuManipulator")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The menu manipulator must be set to get the breadcrumbs array",
            )],
        )?);
    }
    this.get("menuManipulator")?
        .call("getPathAsString", &[menu, separator])
}

/// `isCurrent()`.
fn is_current(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    if this.get("matcher")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The matcher must be set to get the breadcrumbs array",
            )],
        )?);
    }
    this.get("matcher")?.call("isCurrent", &[item])
}

/// `isAncestor()`.
fn is_ancestor(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let depth = &args[1];
    if this.get("matcher")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The matcher must be set to get the breadcrumbs array",
            )],
        )?);
    }
    this.get("matcher")?.call("isAncestor", &[item, depth])
}
