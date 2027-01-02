//! `MenuItem`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/MenuItem.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\MenuItem";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Knp\Menu\ItemInterface",
            "Traversable",
            "IteratorAggregate",
            "Countable",
            "ArrayAccess",
        ])
        .import(&["Traversable"])
        .property("protected $name")
        .property("protected $label")
        .property("protected $linkAttributes = []")
        .property("protected $childrenAttributes = []")
        .property("protected $labelAttributes = []")
        .property("protected $uri")
        .property("protected $attributes = []")
        .property("protected $extras = []")
        .property("protected $display = true")
        .property("protected $displayChildren = true")
        .property("protected $children = []")
        .property("protected $parent")
        .property("protected $isCurrent")
        .property("protected $factory")
        .method(
            "__construct(string $name, FactoryInterface $factory)",
            constructor,
        )
        .method(
            "setFactory(FactoryInterface $factory): ItemInterface",
            set_factory,
        )
        .getter("getName(): string", "name")
        .method("setName(string $name): ItemInterface", set_name)
        .getter("getUri(): ?string", "uri")
        .method("setUri(?string $uri): ItemInterface", set_uri)
        .method("getLabel(): string", get_label)
        .method("setLabel(?string $label): ItemInterface", set_label)
        .getter("getAttributes(): array", "attributes")
        .method(
            "setAttributes(array $attributes): ItemInterface",
            set_attributes,
        )
        .method("getAttribute(string $name, $default = null)", get_attribute)
        .method(
            "setAttribute(string $name, $value): ItemInterface",
            set_attribute,
        )
        .getter("getLinkAttributes(): array", "linkAttributes")
        .method(
            "setLinkAttributes(array $linkAttributes): ItemInterface",
            set_link_attributes,
        )
        .method(
            "getLinkAttribute(string $name, $default = null)",
            get_link_attribute,
        )
        .method(
            "setLinkAttribute(string $name, $value): ItemInterface",
            set_link_attribute,
        )
        .getter("getChildrenAttributes(): array", "childrenAttributes")
        .method(
            "setChildrenAttributes(array $childrenAttributes): ItemInterface",
            set_children_attributes,
        )
        .method(
            "getChildrenAttribute(string $name, $default = null)",
            get_children_attribute,
        )
        .method(
            "setChildrenAttribute(string $name, $value): ItemInterface",
            set_children_attribute,
        )
        .getter("getLabelAttributes(): array", "labelAttributes")
        .method(
            "setLabelAttributes(array $labelAttributes): ItemInterface",
            set_label_attributes,
        )
        .method(
            "getLabelAttribute(string $name, $default = null)",
            get_label_attribute,
        )
        .method(
            "setLabelAttribute(string $name, $value): ItemInterface",
            set_label_attribute,
        )
        .getter("getExtras(): array", "extras")
        .method("setExtras(array $extras): ItemInterface", set_extras)
        .method("getExtra(string $name, $default = null)", get_extra)
        .method("setExtra(string $name, $value): ItemInterface", set_extra)
        .getter("getDisplayChildren(): bool", "displayChildren")
        .method(
            "setDisplayChildren(bool $bool): ItemInterface",
            set_display_children,
        )
        .getter("isDisplayed(): bool", "display")
        .method("setDisplay(bool $bool): ItemInterface", set_display)
        .method(
            "addChild($child, array $options = []): ItemInterface",
            add_child,
        )
        .method("getChild(string $name): ?ItemInterface", get_child)
        .method(
            "reorderChildren(array $order): ItemInterface",
            reorder_children,
        )
        .method("copy(): ItemInterface", copy)
        .method("getLevel(): int", get_level)
        .method("getRoot(): ItemInterface", get_root)
        .method("isRoot(): bool", is_root)
        .getter("getParent(): ?ItemInterface", "parent")
        .method(
            "setParent(?ItemInterface $parent = null): ItemInterface",
            set_parent,
        )
        .getter("getChildren(): array", "children")
        .method("setChildren(array $children): ItemInterface", set_children)
        .method("removeChild($name): ItemInterface", remove_child)
        .method("getFirstChild(): ItemInterface", get_first_child)
        .method("getLastChild(): ItemInterface", get_last_child)
        .method("hasChildren(): bool", has_children)
        .method("setCurrent(?bool $bool): ItemInterface", set_current)
        .getter("isCurrent(): ?bool", "isCurrent")
        .method("isLast(): bool", is_last)
        .method("isFirst(): bool", is_first)
        .method("actsLikeFirst(): bool", acts_like_first)
        .method("actsLikeLast(): bool", acts_like_last)
        .method("count(): int", count)
        .method("getIterator(): Traversable", get_iterator)
        .method("offsetExists($offset): bool", offset_exists)
        .method("offsetGet($offset)", offset_get)
        .method("offsetSet($offset, $value): void", offset_set)
        .method("offsetUnset($offset): void", offset_unset)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let factory = &args[1];
    this.set("name", name.clone())?;
    this.set("factory", factory.clone())?;
    Ok(Value::Null)
}

/// `setFactory()`.
fn set_factory(this: &Value, args: &[Value]) -> Outcome {
    let factory = &args[0];
    this.set("factory", factory.clone())?;
    Ok(this.clone())
}

/// `setName()`.
fn set_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    if same(&this.get("name")?, name) {
        return Ok(this.clone());
    }
    let parent = this.call("getParent", &[])?;
    if !parent.is_null() && parent.has_item(name)? {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "Cannot rename item, name is already used by sibling.",
            )],
        )?);
    }
    let old_name = this.get("name")?;
    this.set("name", name.clone())?;
    if !parent.is_null() {
        let mut names = php::array_keys(&[&parent.call("getChildren", &[])?])?;
        let items = php::array_values(&[&parent.call("getChildren", &[])?])?;
        let offset = php::array_search(&[&old_name, &names])?;
        php::assign(&mut names, &[Some(offset.clone())], name.clone())?;
        let children = php::array_combine(&[&names, &items])?;
        parent.call("setChildren", &[&children])?;
    }
    Ok(this.clone())
}

/// `setUri()`.
fn set_uri(this: &Value, args: &[Value]) -> Outcome {
    let uri = &args[0];
    this.set("uri", uri.clone())?;
    Ok(this.clone())
}

/// `getLabel()`.
fn get_label(this: &Value, _: &[Value]) -> Outcome {
    Ok(match this.get("label")? {
        Value::Null => this.get("name")?,
        value => value,
    })
}

/// `setLabel()`.
fn set_label(this: &Value, args: &[Value]) -> Outcome {
    let label = &args[0];
    this.set("label", label.clone())?;
    Ok(this.clone())
}

/// `setAttributes()`.
fn set_attributes(this: &Value, args: &[Value]) -> Outcome {
    let attributes = &args[0];
    this.set("attributes", attributes.clone())?;
    Ok(this.clone())
}

/// `getAttribute()`.
fn get_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    Ok(match this.get("attributes")?.item(name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `setAttribute()`.
fn set_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("attributes", &[Some(name.clone())], value.clone())?;
    Ok(this.clone())
}

/// `setLinkAttributes()`.
fn set_link_attributes(this: &Value, args: &[Value]) -> Outcome {
    let link_attributes = &args[0];
    this.set("linkAttributes", link_attributes.clone())?;
    Ok(this.clone())
}

/// `getLinkAttribute()`.
fn get_link_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    Ok(match this.get("linkAttributes")?.item(name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `setLinkAttribute()`.
fn set_link_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("linkAttributes", &[Some(name.clone())], value.clone())?;
    Ok(this.clone())
}

/// `setChildrenAttributes()`.
fn set_children_attributes(this: &Value, args: &[Value]) -> Outcome {
    let children_attributes = &args[0];
    this.set("childrenAttributes", children_attributes.clone())?;
    Ok(this.clone())
}

/// `getChildrenAttribute()`.
fn get_children_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    Ok(match this.get("childrenAttributes")?.item(name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `setChildrenAttribute()`.
fn set_children_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("childrenAttributes", &[Some(name.clone())], value.clone())?;
    Ok(this.clone())
}

/// `setLabelAttributes()`.
fn set_label_attributes(this: &Value, args: &[Value]) -> Outcome {
    let label_attributes = &args[0];
    this.set("labelAttributes", label_attributes.clone())?;
    Ok(this.clone())
}

/// `getLabelAttribute()`.
fn get_label_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    Ok(match this.get("labelAttributes")?.item(name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `setLabelAttribute()`.
fn set_label_attribute(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("labelAttributes", &[Some(name.clone())], value.clone())?;
    Ok(this.clone())
}

/// `setExtras()`.
fn set_extras(this: &Value, args: &[Value]) -> Outcome {
    let extras = &args[0];
    this.set("extras", extras.clone())?;
    Ok(this.clone())
}

/// `getExtra()`.
fn get_extra(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let default = &args[1];
    Ok(match this.get("extras")?.item(name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `setExtra()`.
fn set_extra(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let value = &args[1];
    this.assign_item("extras", &[Some(name.clone())], value.clone())?;
    Ok(this.clone())
}

/// `setDisplayChildren()`.
fn set_display_children(this: &Value, args: &[Value]) -> Outcome {
    let bool = &args[0];
    this.set("displayChildren", bool.clone())?;
    Ok(this.clone())
}

/// `setDisplay()`.
fn set_display(this: &Value, args: &[Value]) -> Outcome {
    let bool = &args[0];
    this.set("display", bool.clone())?;
    Ok(this.clone())
}

/// `addChild()`.
fn add_child(this: &Value, args: &[Value]) -> Outcome {
    let mut child = args[0].clone();
    let options = &args[1];
    if !child.is_a(r"Knp\Menu\ItemInterface") {
        child = this
            .get("factory")?
            .call("createItem", &[&child, options])?;
    } else if !child.call("getParent", &[])?.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "Cannot add menu item as child, it already belongs to another menu (e.g. has a \
                 parent).",
            )],
        )?);
    }
    child.call("setParent", &[this])?;
    this.assign_item(
        "children",
        &[Some(child.call("getName", &[])?)],
        child.clone(),
    )?;
    Ok(child)
}

/// `getChild()`.
fn get_child(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    Ok(match this.get("children")?.item(name)? {
        Value::Null => Value::Null,
        value => value,
    })
}

/// `reorderChildren()`.
fn reorder_children(this: &Value, args: &[Value]) -> Outcome {
    let order = &args[0];
    if !same(&php::count(&[order])?, &this.call("count", &[])?) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from(
                "Cannot reorder children, order does not contain all children.",
            )],
        )?);
    }
    let mut new_children = Value::from(PhpArray::new());
    for (_, name) in order.pairs()? {
        if !this.get("children")?.has_item(&name)? {
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::concat(&[
                    &Value::from("Cannot find children named "),
                    &name,
                ])?],
            )?);
        }
        let child = this.get("children")?.item(&name)?;
        php::assign(&mut new_children, &[Some(name.clone())], child.clone())?;
    }
    this.call("setChildren", &[&new_children])?;
    Ok(this.clone())
}

/// `copy()`.
fn copy(this: &Value, _: &[Value]) -> Outcome {
    let new_menu = php::clone(this)?;
    new_menu.call("setChildren", &[&Value::from(PhpArray::new())])?;
    new_menu.call("setParent", &[])?;
    for (_, child) in this.call("getChildren", &[])?.pairs()? {
        new_menu.call("addChild", &[&child.call("copy", &[])?])?;
    }
    Ok(new_menu)
}

/// `getLevel()`.
fn get_level(this: &Value, _: &[Value]) -> Outcome {
    Ok(if this.get("parent")?.is_truthy() {
        ops::add(&this.get("parent")?.call("getLevel", &[])?, &Value::from(1))?
    } else {
        Value::from(0)
    })
}

/// `getRoot()`.
fn get_root(this: &Value, _: &[Value]) -> Outcome {
    let mut found = this.clone();
    loop {
        let parent = found.call("getParent", &[])?;
        if !parent.is_truthy() {
            return Ok(found);
        }
        found = parent;
    }
}

/// `isRoot()`.
fn is_root(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(this.get("parent")?.is_null()))
}

/// `setParent()`.
fn set_parent(this: &Value, args: &[Value]) -> Outcome {
    let parent = &args[0];
    if same(parent, this) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Item cannot be a child of itself")],
        )?);
    }
    this.set("parent", parent.clone())?;
    Ok(this.clone())
}

/// `setChildren()`.
fn set_children(this: &Value, args: &[Value]) -> Outcome {
    let children = &args[0];
    this.set("children", children.clone())?;
    Ok(this.clone())
}

/// `removeChild()`.
fn remove_child(this: &Value, args: &[Value]) -> Outcome {
    let mut name = args[0].clone();
    name = if name.is_a(r"Knp\Menu\ItemInterface") {
        name.call("getName", &[])?
    } else {
        name.clone()
    };
    if this.get("children")?.has_item(&name)? {
        this.get("children")?
            .item(&name)?
            .call("setParent", &[&Value::Null])?;
        this.unset_item("children", &name)?;
    }
    Ok(this.clone())
}

/// `getFirstChild()`.
fn get_first_child(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("children")?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Cannot get first child: there are no children.",
            )],
        )?);
    }
    php::reset(&[&this.get("children")?])
}

/// `getLastChild()`.
fn get_last_child(this: &Value, _: &[Value]) -> Outcome {
    if !this.get("children")?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Cannot get last child: there are no children.",
            )],
        )?);
    }
    php::end(&[&this.get("children")?])
}

/// `hasChildren()`.
fn has_children(this: &Value, _: &[Value]) -> Outcome {
    for (_, child) in this.get("children")?.pairs()? {
        if child.call("isDisplayed", &[])?.is_truthy() {
            return Ok(Value::from(true));
        }
    }
    Ok(Value::from(false))
}

/// `setCurrent()`.
fn set_current(this: &Value, args: &[Value]) -> Outcome {
    let bool = &args[0];
    this.set("isCurrent", bool.clone())?;
    Ok(this.clone())
}

/// `isLast()`.
fn is_last(this: &Value, _: &[Value]) -> Outcome {
    if this.get("parent")?.is_null() {
        return Ok(Value::from(false));
    }
    Ok(Value::from(same(
        &this.get("parent")?.call("getLastChild", &[])?,
        this,
    )))
}

/// `isFirst()`.
fn is_first(this: &Value, _: &[Value]) -> Outcome {
    if this.get("parent")?.is_null() {
        return Ok(Value::from(false));
    }
    Ok(Value::from(same(
        &this.get("parent")?.call("getFirstChild", &[])?,
        this,
    )))
}

/// `actsLikeFirst()`.
fn acts_like_first(this: &Value, _: &[Value]) -> Outcome {
    if this.get("parent")?.is_null() {
        return Ok(Value::from(false));
    }
    if !this.call("isDisplayed", &[])?.is_truthy() {
        return Ok(Value::from(false));
    }
    if this.call("isFirst", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let children = this.get("parent")?.call("getChildren", &[])?;
    for (_, child) in children.pairs()? {
        if child.call("isDisplayed", &[])?.is_truthy() {
            return Ok(Value::from(same(
                &child.call("getName", &[])?,
                &this.call("getName", &[])?,
            )));
        }
    }
    Ok(Value::from(false))
}

/// `actsLikeLast()`.
fn acts_like_last(this: &Value, _: &[Value]) -> Outcome {
    if this.get("parent")?.is_null() {
        return Ok(Value::from(false));
    }
    if !this.call("isDisplayed", &[])?.is_truthy() {
        return Ok(Value::from(false));
    }
    if this.call("isLast", &[])?.is_truthy() {
        return Ok(Value::from(true));
    }
    let children = php::array_reverse(&[&this.get("parent")?.call("getChildren", &[])?])?;
    for (_, child) in children.pairs()? {
        if child.call("isDisplayed", &[])?.is_truthy() {
            return Ok(Value::from(same(
                &child.call("getName", &[])?,
                &this.call("getName", &[])?,
            )));
        }
    }
    Ok(Value::from(false))
}

/// `count()`.
fn count(this: &Value, _: &[Value]) -> Outcome {
    php::count(&[&this.get("children")?])
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    construct("ArrayIterator", &[&this.get("children")?])
}

/// `offsetExists()`.
fn offset_exists(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    Ok(Value::from(this.get("children")?.has_item(offset)?))
}

/// `offsetGet()`.
fn offset_get(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.call("getChild", &[offset])
}

/// `offsetSet()`.
fn offset_set(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let value = &args[1];
    this.call("addChild", &[offset])?
        .call("setLabel", &[value])?;
    Ok(Value::Null)
}

/// `offsetUnset()`.
fn offset_unset(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    this.call("removeChild", &[offset])?;
    Ok(Value::Null)
}
