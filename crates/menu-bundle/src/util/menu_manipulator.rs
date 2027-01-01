//! `MenuManipulator`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Util/MenuManipulator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Util\MenuManipulator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[r"Knp\Menu\ItemInterface"])
        .method(
            "moveToPosition(ItemInterface $item, int $position): void",
            move_to_position,
        )
        .method(
            "moveChildToPosition(ItemInterface $item, ItemInterface $child, int $position): void",
            move_child_to_position,
        )
        .method(
            "moveToFirstPosition(ItemInterface $item): void",
            move_to_first_position,
        )
        .method(
            "moveToLastPosition(ItemInterface $item): void",
            move_to_last_position,
        )
        .method(
            "slice(ItemInterface $item, $offset, $length = null): ItemInterface",
            slice,
        )
        .method("split(ItemInterface $item, $length): array", split)
        .method(
            "callRecursively(ItemInterface $item, string $method, array $arguments = []): void",
            call_recursively,
        )
        .method(
            "getPathAsString(ItemInterface $item, string $separator = ' > '): string",
            get_path_as_string,
        )
        .method(
            "toArray(ItemInterface $item, ?int $depth = null): array",
            to_array,
        )
        .method(
            "getBreadcrumbsArray(ItemInterface $item, $subItem = null): array",
            get_breadcrumbs_array,
        )
        .method(
            "private buildBreadcrumbsArray(ItemInterface $item): array",
            build_breadcrumbs_array,
        )
        .method(
            "private getBreadcrumbsItem(ItemInterface $item): array",
            get_breadcrumbs_item,
        )
        .register();
}

/// `moveToPosition()`.
fn move_to_position(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let position = &args[1];
    let parent = item.call("getParent", &[])?;
    if !parent.is_null() {
        this.call("moveChildToPosition", &[&parent, item, position])?;
    }
    Ok(Value::Null)
}

/// `moveChildToPosition()`.
fn move_child_to_position(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let child = &args[1];
    let position = &args[2];
    let name = child.call("getName", &[])?;
    let mut order = php::array_keys(&[&item.call("getChildren", &[])?])?;
    let old_position = php::array_search(&[&name, &order])?;
    php::unset(&mut order, &old_position)?;
    order = php::array_values(&[&order])?;
    php::array_splice(&mut order, &[position, &Value::from(0), &name])?;
    item.call("reorderChildren", &[&order])?;
    Ok(Value::Null)
}

/// `moveToFirstPosition()`.
fn move_to_first_position(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    this.call("moveToPosition", &[item, &Value::from(0)])?;
    Ok(Value::Null)
}

/// `moveToLastPosition()`.
fn move_to_last_position(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let parent = item.call("getParent", &[])?;
    if !parent.is_null() {
        this.call("moveToPosition", &[item, &parent.call("count", &[])?])?;
    }
    Ok(Value::Null)
}

/// `slice()`.
fn slice(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut offset = args[1].clone();
    let mut length = args[2].clone();
    let names = php::array_keys(&[&item.call("getChildren", &[])?])?;
    if offset.is_a(r"Knp\Menu\ItemInterface") {
        offset = offset.call("getName", &[])?;
    }
    if !php::is_int(&[&offset])?.is_truthy() {
        offset = php::array_search(&[&offset, &names, &Value::from(true)])?;
        if same(&Value::from(false), &offset) {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&Value::from("Not found.")],
            )?);
        }
    }
    if !length.is_null() {
        if length.is_a(r"Knp\Menu\ItemInterface") {
            length = length.call("getName", &[])?;
        }
        if !php::is_int(&[&length])?.is_truthy() {
            let index = php::array_search(&[&length, &names, &Value::from(true)])?;
            length = if ops::less(&index, &offset) {
                Value::from(0)
            } else {
                ops::sub(&index, &offset)?
            };
        }
    }
    let sliced_item = item.call("copy", &[])?;
    let children = php::array_slice(&[&sliced_item.call("getChildren", &[])?, &offset, &length])?;
    sliced_item.call("setChildren", &[&children])?;
    Ok(sliced_item)
}

/// `split()`.
fn split(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let length = &args[1];
    Ok(Value::from(
        php_array!["primary" => this.call("slice", &[item, &Value::from(0), length])?, "secondary" => this.call("slice", &[item, length])?],
    ))
}

/// `callRecursively()`.
fn call_recursively(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let method = &args[1];
    let arguments = &args[2];
    item.call(
        &method.text()?,
        &php::values(arguments)?.iter().collect::<Vec<_>>(),
    )?;
    for (_, child) in item.call("getChildren", &[])?.pairs()? {
        this.call("callRecursively", &[&child, method, arguments])?;
    }
    Ok(Value::Null)
}

/// `getPathAsString()`.
fn get_path_as_string(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let separator = &args[1];
    let mut children = Value::from(PhpArray::new());
    let mut obj = item.clone();
    loop {
        php::assign(&mut children, &[None], obj.call("getLabel", &[])?)?;

        if !(({
            obj = obj.call("getParent", &[])?;
            obj.clone()
        })
        .is_truthy())
        {
            break;
        }
    }
    php::implode(&[separator, &php::array_reverse(&[&children])?])
}

/// `toArray()`.
fn to_array(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let depth = &args[1];
    let mut array = Value::from(
        php_array!["name" => item.call("getName", &[])?, "label" => item.call("getLabel", &[])?, "uri" => item.call("getUri", &[])?, "attributes" => item.call("getAttributes", &[])?, "labelAttributes" => item.call("getLabelAttributes", &[])?, "linkAttributes" => item.call("getLinkAttributes", &[])?, "childrenAttributes" => item.call("getChildrenAttributes", &[])?, "extras" => item.call("getExtras", &[])?, "display" => item.call("isDisplayed", &[])?, "displayChildren" => item.call("getDisplayChildren", &[])?, "current" => item.call("isCurrent", &[])?],
    );
    if !same(&Value::from(0), depth) {
        let child_depth = if depth.is_null() {
            Value::Null
        } else {
            ops::sub(depth, &Value::from(1))?
        };
        php::assign(
            &mut array,
            &[Some("children".into())],
            Value::from(PhpArray::new()),
        )?;
        for (key, child) in item.call("getChildren", &[])?.pairs()? {
            php::assign(
                &mut array,
                &[Some("children".into()), Some(key.clone())],
                this.call("toArray", &[&child, &child_depth])?,
            )?;
        }
    }
    Ok(array)
}

/// `getBreadcrumbsArray()`.
fn get_breadcrumbs_array(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut sub_item = args[1].clone();
    let mut breadcrumbs = this.call("buildBreadcrumbsArray", &[item])?;
    if sub_item.is_null() {
        return Ok(breadcrumbs);
    }
    if sub_item.is_a(r"Knp\Menu\ItemInterface") {
        php::assign(
            &mut breadcrumbs,
            &[None],
            this.call("getBreadcrumbsItem", &[&sub_item])?,
        )?;
        return Ok(breadcrumbs);
    }
    if !php::is_array(&[&sub_item])?.is_truthy() && !sub_item.is_a("Traversable") {
        sub_item = Value::from(php_array![sub_item.clone()]);
    }
    for (key, mut value) in sub_item.pairs()? {
        {
            let subject = Value::from(true);
            if loose(
                &subject,
                &Value::from(value.is_a(r"Knp\Menu\ItemInterface")),
            ) {
                value = this.call("getBreadcrumbsItem", &[&value])?;
            } else if loose(&subject, &php::is_array(&[&value])?) {
            } else if loose(
                &subject,
                &Value::from(
                    php::is_int(&[&key])?.is_truthy() && php::is_string(&[&value])?.is_truthy(),
                ),
            ) {
                value = Value::from(
                    php_array!["label" => value.clone(), "uri" => Value::Null, "item" => Value::Null],
                );
            } else if loose(&subject, &php::is_scalar(&[&value])?) {
                value = Value::from(
                    php_array!["label" => php::strval(&key)?, "uri" => php::strval(&value)?, "item" => Value::Null],
                );
            } else if loose(&subject, &Value::from(value.is_null())) {
                value = Value::from(
                    php_array!["label" => php::strval(&key)?, "uri" => Value::Null, "item" => Value::Null],
                );
            } else {
                return Err(php::exception(
                    "InvalidArgumentException",
                    &[&php::sprintf(&[
                        &Value::from(
                            "Invalid value supplied for the key \"%s\". It should be an item, an array or \
                 a scalar",
                        ),
                        &key,
                    ])?],
                )?);
            }
        }
        php::assign(&mut breadcrumbs, &[None], value.clone())?;
    }
    Ok(breadcrumbs)
}

/// `buildBreadcrumbsArray()`.
fn build_breadcrumbs_array(this: &Value, args: &[Value]) -> Outcome {
    let mut item = args[0].clone();
    let mut breadcrumb = Value::from(PhpArray::new());
    loop {
        php::assign(
            &mut breadcrumb,
            &[None],
            this.call("getBreadcrumbsItem", &[&item])?,
        )?;

        if !(({
            item = item.call("getParent", &[])?;
            item.clone()
        })
        .is_truthy())
        {
            break;
        }
    }
    php::array_reverse(&[&breadcrumb])
}

/// `getBreadcrumbsItem()`.
fn get_breadcrumbs_item(_: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    Ok(Value::from(
        php_array!["label" => item.call("getLabel", &[])?, "uri" => item.call("getUri", &[])?, "item" => item.clone()],
    ))
}
