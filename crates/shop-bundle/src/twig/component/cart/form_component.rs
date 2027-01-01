//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Cart/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Cart\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_tools::component_tools)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
        ])
        .property("bool $shouldSaveCart = true")
        .property("protected readonly ObjectManager $manager")
        .property("protected readonly EventDispatcherInterface $eventDispatcher")
        .method(
            "__construct(\
                 OrderRepositoryInterface $orderRepository, FormFactoryInterface $formFactory, \
                 string $resourceClass, string $formClass, ObjectManager $manager, \
                 EventDispatcherInterface $eventDispatcher)",
            constructor,
        )
        .method(
            "hydrateResource(mixed $value): ?ResourceInterface",
            hydrate_resource,
        )
        .method("saveCart(): void", save_cart)
        .method("removeItem(int $index): void", remove_item)
        .method("clearCart(): void", clear_cart)
        .method("removeCoupon(): void", remove_coupon)
        .method("private getDataModelValue(): string", get_data_model_value)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "saveCart",
            "PreReRender",
            &[("priority", (-100_i64).into())],
        )
        .attribute("removeItem", "LiveAction", &[])
        .attribute("removeItem($index)", "LiveArg", &[])
        .attribute("clearCart", "LiveAction", &[])
        .attribute("removeCoupon", "LiveAction", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("manager", args[4].clone())?;
    this.set("eventDispatcher", args[5].clone())?;
    let order_repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.call(
        "initialize",
        &[order_repository, form_factory, resource_class, form_class],
    )?;
    Ok(Value::Null)
}

/// `hydrateResource()`.
fn hydrate_resource(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_truthy() {
        return this.call("createResource", &[]);
    }
    let order = this.get("repository")?.call("find", &[value])?;
    if !order.is_a(r"Sylius\Component\Core\Model\OrderInterface")
        || same(
            &order.call("getCheckoutState", &[])?,
            &Value::from("completed"),
        )
    {
        return this.call("createResource", &[]);
    }
    Ok(order)
}

/// `saveCart()`.
fn save_cart(this: &Value, _: &[Value]) -> Outcome {
    if this.get("shouldSaveCart")?.is_truthy()
        && !(match this.get("resource")? {
            Value::Null => Value::Null,
            object => object.call("getId", &[])?,
        })
        .is_null()
    {
        let form = this.call("getForm", &[])?;
        if form.call("isValid", &[])?.is_truthy() {
            this.get("eventDispatcher")?.call(
                "dispatch",
                &[
                    &construct(
                        r"Symfony\Component\EventDispatcher\GenericEvent",
                        &[&form.call("getData", &[])?],
                    )?,
                    &Value::from("sylius.cart_change"),
                ],
            )?;
            this.get("manager")?.call("flush", &[])?;
            this.get("eventDispatcher")?.call(
                "dispatch",
                &[
                    &construct(
                        r"Symfony\Component\EventDispatcher\GenericEvent",
                        &[&form.call("getData", &[])?],
                    )?,
                    &Value::from("sylius.cart_post_change"),
                ],
            )?;
            this.call(
                "emit",
                &[
                    &Value::from("sylius:shop:cart_changed"),
                    &Value::from(php_array!["cartId" => this.get("resource")?.call("getId", &[])?]),
                ],
            )?;
        }
    }
    Ok(Value::Null)
}

/// `removeItem()`.
fn remove_item(this: &Value, args: &[Value]) -> Outcome {
    let index = &args[0];
    if (match this.get("resource")? {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
    .is_null()
    {
        return Ok(Value::Null);
    }
    let mut data = this.get("formValues")?.item(&Value::from("items"))?;
    php::unset(&mut data, index)?;
    this.assign_item(
        "formValues",
        &[Some("items".into())],
        php::array_values(&[&data])?,
    )?;
    let order_item = this
        .get("resource")?
        .call("getItems", &[])?
        .call("get", &[index])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[&order_item],
            )?,
            &Value::from("sylius.cart_item_remove"),
        ],
    )?;
    this.get("manager")?
        .call("persist", &[&this.get("resource")?])?;
    this.get("manager")?.call("flush", &[])?;
    this.get("manager")?
        .call("refresh", &[&this.get("resource")?])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[
                    &order_item,
                    &Value::from(php_array!["cart" => this.get("resource")?]),
                ],
            )?,
            &Value::from("sylius.cart_item_post_remove"),
        ],
    )?;
    this.set("shouldSaveCart", Value::from(false))?;
    this.call("submitForm", &[])?;
    this.call(
        "emit",
        &[
            &Value::from("sylius:shop:cart_changed"),
            &Value::from(php_array!["cartId" => this.get("resource")?.call("getId", &[])?]),
        ],
    )?;
    Ok(Value::Null)
}

/// `clearCart()`.
fn clear_cart(this: &Value, _: &[Value]) -> Outcome {
    if (match this.get("resource")? {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
    .is_null()
    {
        return Ok(Value::Null);
    }
    this.assign_item(
        "formValues",
        &[Some("items".into())],
        Value::from(PhpArray::new()),
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[&this.get("resource")?],
            )?,
            &Value::from("sylius.cart_clear"),
        ],
    )?;
    let cleared_cart = this.get("resource")?;
    let cleared_cart_id = cleared_cart.call("getId", &[])?;
    this.get("manager")?
        .call("remove", &[&this.get("resource")?])?;
    this.get("manager")?.call("flush", &[])?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &construct(
                r"Symfony\Component\EventDispatcher\GenericEvent",
                &[
                    &cleared_cart,
                    &Value::from(php_array!["cartId" => cleared_cart_id.clone()]),
                ],
            )?,
            &Value::from("sylius.cart_post_clear"),
        ],
    )?;
    this.set("resource", this.call("createResource", &[])?)?;
    this.call("resetForm", &[])?;
    this.set("isValidated", Value::from(false))?;
    this.set("validatedFields", Value::from(PhpArray::new()))?;
    this.set("shouldSaveCart", Value::from(false))?;
    this.call("submitForm", &[])?;
    this.call("emit", &[&Value::from("sylius:shop:cart_cleared")])?;
    Ok(Value::Null)
}

/// `removeCoupon()`.
fn remove_coupon(this: &Value, _: &[Value]) -> Outcome {
    this.assign_item("formValues", &[Some("promotionCoupon".into())], "".into())?;
    this.call("submitForm", &[])?;
    Ok(Value::Null)
}

/// `getDataModelValue()`.
fn get_data_model_value(_: &Value, _: &[Value]) -> Outcome {
    Ok("debounce(500)|*".into())
}
