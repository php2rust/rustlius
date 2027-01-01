//! `Helper`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Twig/Helper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Twig\Helper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Knp\Menu\Matcher\MatcherInterface",
            r"Knp\Menu\Provider\MenuProviderInterface",
            r"Knp\Menu\Renderer\RendererProviderInterface",
            r"Knp\Menu\Util\MenuManipulator",
        ])
        .property("private RendererProviderInterface $rendererProvider")
        .property("private ?MenuProviderInterface $menuProvider")
        .property("private ?MenuManipulator $menuManipulator")
        .property("private ?MatcherInterface $matcher")
        .method(
            "__construct(\
                 RendererProviderInterface $rendererProvider, ?MenuProviderInterface \
                 $menuProvider = null, ?MenuManipulator $menuManipulator = null, \
                 ?MatcherInterface $matcher = null)",
            constructor,
        )
        .method(
            "get($menu, array $path = [], array $options = []): ItemInterface",
            get,
        )
        .method(
            "render($menu, array $options = [], ?string $renderer = null): string",
            render,
        )
        .method(
            "getBreadcrumbsArray($menu, $subItem = null): array",
            get_breadcrumbs_array,
        )
        .method("getCurrentItem($menu): ?ItemInterface", get_current_item)
        .method("private castMenu($menu): ItemInterface", cast_menu)
        .method(
            "private retrieveCurrentItem(ItemInterface $item): ?ItemInterface",
            retrieve_current_item,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("rendererProvider", args[0].clone())?;
    this.set("menuProvider", args[1].clone())?;
    this.set("menuManipulator", args[2].clone())?;
    this.set("matcher", args[3].clone())?;
    Ok(Value::Null)
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let mut menu = args[0].clone();
    let path = &args[1];
    let options = &args[2];
    if !menu.is_a(r"Knp\Menu\ItemInterface") {
        if this.get("menuProvider")?.is_null() {
            return Err(php::exception(
                "BadMethodCallException",
                &[&Value::from(
                    "A menu provider must be set to retrieve a menu",
                )],
            )?);
        }
        let menu_name = menu.clone();
        menu = this
            .get("menuProvider")?
            .call("get", &[&menu_name, options])?;
    }
    for (_, child) in path.pairs()? {
        menu = menu.call("getChild", &[&child])?;
        if menu.is_null() {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from("The menu has no child named \"%s\""),
                    &child,
                ])?],
            )?);
        }
    }
    Ok(menu)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let mut menu = args[0].clone();
    let options = &args[1];
    let renderer = &args[2];
    menu = this.call("castMenu", &[&menu])?;
    this.get("rendererProvider")?
        .call("get", &[renderer])?
        .call("render", &[&menu, options])
}

/// `getBreadcrumbsArray()`.
fn get_breadcrumbs_array(this: &Value, args: &[Value]) -> Outcome {
    let mut menu = args[0].clone();
    let sub_item = &args[1];
    if this.get("menuManipulator")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The menu manipulator must be set to get the breadcrumbs array",
            )],
        )?);
    }
    menu = this.call("castMenu", &[&menu])?;
    this.get("menuManipulator")?
        .call("getBreadcrumbsArray", &[&menu, sub_item])
}

/// `getCurrentItem()`.
fn get_current_item(this: &Value, args: &[Value]) -> Outcome {
    let mut menu = args[0].clone();
    menu = this.call("castMenu", &[&menu])?;
    this.call("retrieveCurrentItem", &[&menu])
}

/// `castMenu()`.
fn cast_menu(this: &Value, args: &[Value]) -> Outcome {
    let mut menu = args[0].clone();
    if !menu.is_a(r"Knp\Menu\ItemInterface") {
        let mut path = Value::from(PhpArray::new());
        if php::is_array(&[&menu])?.is_truthy() {
            if !menu.is_truthy() {
                return Err(php::exception(
                    "InvalidArgumentException",
                    &[&Value::from("The array cannot be empty")],
                )?);
            }
            path = menu.clone();
            menu = php::array_shift(&mut path, &[])?;
        }
        return this.call("get", &[&menu, &path]);
    }
    Ok(menu)
}

/// `retrieveCurrentItem()`.
fn retrieve_current_item(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    if this.get("matcher")?.is_null() {
        return Err(php::exception(
            "BadMethodCallException",
            &[&Value::from(
                "The matcher must be set to get the current item of a menu",
            )],
        )?);
    }
    if this.get("matcher")?.call("isCurrent", &[item])?.is_truthy() {
        return Ok(item.clone());
    }
    if this
        .get("matcher")?
        .call("isAncestor", &[item])?
        .is_truthy()
    {
        for (_, child) in item.call("getChildren", &[])?.pairs()? {
            let current_item = this.call("retrieveCurrentItem", &[&child])?;
            if !current_item.is_null() {
                return Ok(current_item);
            }
        }
    }
    Ok(Value::Null)
}
