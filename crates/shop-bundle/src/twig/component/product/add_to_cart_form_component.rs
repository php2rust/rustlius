//! `AddToCartFormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Product/AddToCartFormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Twig\Component\Product\AddToCartFormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS).uses(ux_components::component_tools::component_tools).uses(ux_components::component_with_form::component_with_form).uses(ux_components::default_action::default_action).uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component).uses(crate::twig::component::product::trait_::product_live_prop::product_live_prop).uses(crate::twig::component::product::trait_::product_variant_live_prop::product_variant_live_prop).uses(ui_bundle::twig::component::template_prop::template_prop)
.import(&[r"Doctrine\Persistence\ObjectManager", r"Sylius\Bundle\OrderBundle\Adder\CartItemAdderInterface", r"Sylius\Bundle\OrderBundle\Factory\AddToCartCommandFactoryInterface", r"Sylius\Component\Core\Factory\CartItemFactoryInterface", r"Sylius\Component\Core\Repository\ProductRepositoryInterface", r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface", r"Sylius\Component\Order\Context\CartContextInterface", r"Symfony\Component\EventDispatcher\EventDispatcherInterface", r"Symfony\Component\Form\FormFactoryInterface", r"Symfony\Component\Form\FormInterface", r"Symfony\Component\HttpFoundation\RequestStack", r"Symfony\Component\HttpFoundation\Response", r"Symfony\Component\Routing\RouterInterface"])
.property("string $routeName = 'sylius_shop_cart_summary'")
.property("array $routeParameters = []")
.property("protected readonly FormFactoryInterface $formFactory")
.property("protected readonly ObjectManager $manager")
.property("protected readonly RouterInterface $router")
.property("protected readonly RequestStack $requestStack")
.property("protected readonly EventDispatcherInterface $eventDispatcher")
.property("protected readonly CartContextInterface $cartContext")
.property("protected readonly AddToCartCommandFactoryInterface $addToCartCommandFactory")
.property("protected readonly CartItemFactoryInterface $cartItemFactory")
.property("protected readonly string $formClass")
.property("protected readonly ?CartItemAdderInterface $cartItemAdder")
.method("__construct(\
                 FormFactoryInterface $formFactory, ObjectManager $manager, RouterInterface \
                 $router, RequestStack $requestStack, EventDispatcherInterface \
                 $eventDispatcher, CartContextInterface $cartContext, \
                 AddToCartCommandFactoryInterface $addToCartCommandFactory, \
                 CartItemFactoryInterface $cartItemFactory, string $formClass, \
                 ProductRepositoryInterface $productRepository, \
                 ProductVariantRepositoryInterface $productVariantRepository, \
                 ?CartItemAdderInterface $cartItemAdder = null)", constructor)
.method("postMount(): void", post_mount)
.method("variantChanged(): void", variant_changed)
.method("addToCart(\
                 ?string $routeName = null, array $routeParameters = [], ?string \
                 $idRouteParameter = null, bool $addFlashMessage = true): ?Response", add_to_cart)
.method("protected instantiateForm(): FormInterface", instantiate_form)
.attribute("", "AsLiveComponent", &[])
.attribute("$routeName", "LiveProp", &[])
.attribute("$routeParameters", "LiveProp", &[])
.attribute("postMount", "PostMount", &[("priority", 100.into())])
.attribute("variantChanged", "PreReRender", &[("priority", (-100_i64).into())])
.attribute("addToCart", "LiveAction", &[])
.attribute("addToCart($routeName)", "LiveArg", &[])
.attribute("addToCart($routeParameters)", "LiveArg", &[])
.attribute("addToCart($idRouteParameter)", "LiveArg", &[])
.attribute("addToCart($addFlashMessage)", "LiveArg", &[])
.register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formFactory", args[0].clone())?;
    this.set("manager", args[1].clone())?;
    this.set("router", args[2].clone())?;
    this.set("requestStack", args[3].clone())?;
    this.set("eventDispatcher", args[4].clone())?;
    this.set("cartContext", args[5].clone())?;
    this.set("addToCartCommandFactory", args[6].clone())?;
    this.set("cartItemFactory", args[7].clone())?;
    this.set("formClass", args[8].clone())?;
    this.set("cartItemAdder", args[11].clone())?;
    let product_repository = &args[9];
    let product_variant_repository = &args[10];
    this.call("initializeProduct", &[product_repository])?;
    this.call("initializeProductVariant", &[product_variant_repository])?;
    if this.get("cartItemAdder")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/shop-bundle"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Sylius\Bundle\OrderBundle\Adder\CartItemAdderInterface"),
            &Value::from(r"Sylius\Bundle\ShopBundle\Twig\Component\Product\AddToCartFormComponent"),
        ])?;
    }
    Ok(Value::Null)
}

/// `postMount()`.
fn post_mount(this: &Value, _: &[Value]) -> Outcome {
    this.set("isValidated", Value::from(true))?;
    Ok(Value::Null)
}

/// `variantChanged()`.
fn variant_changed(this: &Value, _: &[Value]) -> Outcome {
    let add_to_cart_command = this.call("getForm", &[])?.call("getData", &[])?;
    let new_variant = add_to_cart_command
        .call("getCartItem", &[])?
        .call("getVariant", &[])?;
    if same(&new_variant, &this.get("variant")?) {
        return Ok(Value::Null);
    }
    this.set("variant", new_variant.clone())?;
    this.call("emit", &[&Value::from("sylius:shop:variant_changed"), &Value::from(php_array!["variantId" => match this.get("variant")? { Value::Null => Value::Null, object => object.call("getId", &[])? }])])?;
    Ok(Value::Null)
}

/// `addToCart()`.
fn add_to_cart(this: &Value, args: &[Value]) -> Outcome {
    let route_name = &args[0];
    let mut route_parameters = args[1].clone();
    let id_route_parameter = &args[2];
    let add_flash_message = &args[3];
    this.call("submitForm", &[])?;
    let add_to_cart_command = this.call("getForm", &[])?.call("getData", &[])?;
    if this.get("cartItemAdder")?.is_null() {
        this.get("eventDispatcher")?.call(
            "dispatch",
            &[
                &construct(
                    r"Symfony\Component\EventDispatcher\GenericEvent",
                    &[&add_to_cart_command],
                )?,
                &Value::from("sylius.cart_item_add"),
            ],
        )?;
        this.get("manager")?
            .call("persist", &[&add_to_cart_command.call("getCart", &[])?])?;
        this.get("manager")?.call("flush", &[])?;
        this.get("eventDispatcher")?.call(
            "dispatch",
            &[
                &construct(
                    r"Symfony\Component\EventDispatcher\GenericEvent",
                    &[&add_to_cart_command],
                )?,
                &Value::from("sylius.cart_item_post_add"),
            ],
        )?;
    } else {
        this.get("cartItemAdder")?
            .call("add", &[&add_to_cart_command])?;
    }
    if add_flash_message.is_truthy() {
        call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?
        .call(
            "add",
            &[
                &Value::from("success"),
                &Value::from("sylius.cart.add_item"),
            ],
        )?;
    }
    if !id_route_parameter.is_null() {
        php::assign(
            &mut route_parameters,
            &[Some(id_route_parameter.clone())],
            add_to_cart_command
                .call("getCart", &[])?
                .call("getId", &[])?,
        )?;
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call(
            "generate",
            &[
                &match route_name.clone() {
                    Value::Null => this.get("routeName")?,
                    value => value,
                },
                &php::array_merge(&[&this.get("routeParameters")?, &route_parameters])?,
            ],
        )?],
    )
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    let add_to_cart_command = this.get("addToCartCommandFactory")?.call(
        "createWithCartAndCartItem",
        &[
            &this.get("cartContext")?.call("getCart", &[])?,
            &this
                .get("cartItemFactory")?
                .call("createForProduct", &[&this.get("product")?])?,
        ],
    )?;
    this.get("formFactory")?.call(
        "create",
        &[
            &this.get("formClass")?,
            &add_to_cart_command,
            &Value::from(php_array!["product" => this.get("product")?]),
        ],
    )
}
