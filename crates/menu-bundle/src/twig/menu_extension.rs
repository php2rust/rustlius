//! `MenuExtension`.
//!
//! Without `getLastModified()`, which only tells a template cache whether
//! the PHP file has changed.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Twig/MenuExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Twig\MenuExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Knp\Menu\Matcher\MatcherInterface",
            r"Knp\Menu\Util\MenuManipulator",
        ])
        .property("private ?MenuRuntimeExtension $runtimeExtension = null")
        .method(
            "__construct(\
                 ?Helper $helper = null, ?MatcherInterface $matcher = null, ?MenuManipulator \
                 $menuManipulator = null)",
            constructor,
        )
        .method("getFunctions(): array", get_functions)
        .method("getFilters(): array", get_filters)
        .method("getTests(): array", get_tests)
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
        .method("static spaceless(string $content): string", spaceless)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let helper = &args[0];
    let matcher = &args[1];
    let menu_manipulator = &args[2];
    if !helper.is_null() {
        php::trigger_error(&[
            &Value::from(
                "Injecting dependencies is deprecated since v3.6 and will be removed in v4.",
            ),
            &Value::from(16384),
        ])?;
        this.set(
            "runtimeExtension",
            construct(
                r"Knp\Menu\Twig\MenuRuntimeExtension",
                &[helper, matcher, menu_manipulator],
            )?,
        )?;
    }
    Ok(Value::Null)
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    let legacy = Value::from(!this.get("runtimeExtension")?.is_null());
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("knp_menu_get"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "get"])
                } else {
                    Value::from(php_array![r"Knp\Menu\Twig\MenuRuntimeExtension", "get"])
                }
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("knp_menu_render"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "render"])
                } else {
                    Value::from(php_array![r"Knp\Menu\Twig\MenuRuntimeExtension", "render"])
                },
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("knp_menu_get_breadcrumbs_array"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "getBreadcrumbsArray"])
                } else {
                    Value::from(php_array![
                        r"Knp\Menu\Twig\MenuRuntimeExtension",
                        "getBreadcrumbsArray"
                    ])
                }
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("knp_menu_get_current_item"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "getCurrentItem"])
                } else {
                    Value::from(php_array![
                        r"Knp\Menu\Twig\MenuRuntimeExtension",
                        "getCurrentItem"
                    ])
                }
            ]
        )?
    ]))
}

/// `getFilters()`.
fn get_filters(this: &Value, _: &[Value]) -> Outcome {
    let legacy = Value::from(!this.get("runtimeExtension")?.is_null());
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("knp_menu_as_string"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "pathAsString"])
                } else {
                    Value::from(php_array![
                        r"Knp\Menu\Twig\MenuRuntimeExtension",
                        "pathAsString"
                    ])
                }
            ]
        )?,
        construct(
            r"Twig\TwigFilter",
            &[
                &Value::from("knp_menu_spaceless"),
                &Value::from(php_array![r"Knp\Menu\Twig\MenuExtension", "spaceless"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?
    ]))
}

/// `getTests()`.
fn get_tests(this: &Value, _: &[Value]) -> Outcome {
    let legacy = Value::from(!this.get("runtimeExtension")?.is_null());
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigTest",
            &[
                &Value::from("knp_menu_current"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "isCurrent"])
                } else {
                    Value::from(php_array![
                        r"Knp\Menu\Twig\MenuRuntimeExtension",
                        "isCurrent"
                    ])
                }
            ]
        )?,
        construct(
            r"Twig\TwigTest",
            &[
                &Value::from("knp_menu_ancestor"),
                &if legacy.is_truthy() {
                    Value::from(php_array![this.clone(), "isAncestor"])
                } else {
                    Value::from(php_array![
                        r"Knp\Menu\Twig\MenuRuntimeExtension",
                        "isAncestor"
                    ])
                }
            ]
        )?
    ]))
}

/// `get()`.
fn get(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let path = &args[1];
    let options = &args[2];
    this.get("runtimeExtension")?
        .call("get", &[menu, path, options])
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let options = &args[1];
    let renderer = &args[2];
    this.get("runtimeExtension")?
        .call("render", &[menu, options, renderer])
}

/// `getBreadcrumbsArray()`.
fn get_breadcrumbs_array(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let sub_item = &args[1];
    this.get("runtimeExtension")?
        .call("getBreadcrumbsArray", &[menu, sub_item])
}

/// `getCurrentItem()`.
fn get_current_item(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    this.get("runtimeExtension")?
        .call("getCurrentItem", &[menu])
}

/// `pathAsString()`.
fn path_as_string(this: &Value, args: &[Value]) -> Outcome {
    let menu = &args[0];
    let separator = &args[1];
    this.get("runtimeExtension")?
        .call("pathAsString", &[menu, separator])
}

/// `isCurrent()`.
fn is_current(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    this.get("runtimeExtension")?.call("isCurrent", &[item])
}

/// `isAncestor()`.
fn is_ancestor(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let depth = &args[1];
    this.get("runtimeExtension")?
        .call("isAncestor", &[item, depth])
}

/// `spaceless()`.
fn spaceless(_: &Value, args: &[Value]) -> Outcome {
    let content = &args[0];
    php::trim(&[&php::strval(&php::preg_replace(&[
        &Value::from(r"/>\s+</"),
        &Value::from("><"),
        content,
    ])?)?])
}
