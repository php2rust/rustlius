//! `ContactController`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Controller/ContactController.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Controller\ContactController";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\Mailer\ContactEmailManagerInterface",
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Sylius\Component\Customer\Context\CustomerContextInterface",
            r"Sylius\Component\Locale\Context\LocaleContextInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private RouterInterface $router")
        .property("private FormFactoryInterface $formFactory")
        .property("private Environment $templatingEngine")
        .property("private ChannelContextInterface $channelContext")
        .property("private CustomerContextInterface $customerContext")
        .property("private LocaleContextInterface $localeContext")
        .property("private ContactEmailManagerInterface $contactEmailManager")
        .method(
            "__construct(\
                 RouterInterface $router, FormFactoryInterface $formFactory, Environment \
                 $templatingEngine, ChannelContextInterface $channelContext, \
                 CustomerContextInterface $customerContext, LocaleContextInterface \
                 $localeContext, ContactEmailManagerInterface $contactEmailManager)",
            constructor,
        )
        .method("requestAction(Request $request): Response", request_action)
        .method(
            "private getSyliusAttribute(\
                 Request $request, string $attributeName, ?string $default): ?string",
            get_sylius_attribute,
        )
        .method("private getFormOptions(): array", get_form_options)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("router", args[0].clone())?;
    this.set("formFactory", args[1].clone())?;
    this.set("templatingEngine", args[2].clone())?;
    this.set("channelContext", args[3].clone())?;
    this.set("customerContext", args[4].clone())?;
    this.set("localeContext", args[5].clone())?;
    this.set("contactEmailManager", args[6].clone())?;
    Ok(Value::Null)
}

/// `requestAction()`.
fn request_action(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let flash_bag;
    let form_type = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("form"),
            &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\ContactType"),
        ],
    )?;
    let form = this.get("formFactory")?.call(
        "create",
        &[&form_type, &Value::Null, &this.call("getFormOptions", &[])?],
    )?;
    if request
        .call("isMethod", &[&Value::from("POST")])?
        .is_truthy()
        && form
            .call("handleRequest", &[request])?
            .call("isSubmitted", &[])?
            .is_truthy()
        && form.call("isValid", &[])?.is_truthy()
    {
        let data = form.call("getData", &[])?;
        assert::is_array(&[&data])?;
        let channel = this.get("channelContext")?.call("getChannel", &[])?;
        assert::is_instance_of(&[
            &channel,
            &Value::from(r"Sylius\Component\Core\Model\ChannelInterface"),
        ])?;
        let contact_email = channel.call("getContactEmail", &[])?;
        let redirect_route = this.call(
            "getSyliusAttribute",
            &[request, &Value::from("redirect"), &Value::from("referer")],
        )?;
        if contact_email.is_null() {
            let error_message = this.call(
                "getSyliusAttribute",
                &[
                    request,
                    &Value::from("error_flash"),
                    &Value::from("sylius.contact.request_error"),
                ],
            )?;
            flash_bag = request
                .call("getSession", &[])?
                .call("getBag", &[&Value::from("flashes")])?;
            flash_bag.call("add", &[&Value::from("error"), &error_message])?;
            return construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&this.get("router")?.call("generate", &[&redirect_route])?],
            );
        }
        let locale_code = this.get("localeContext")?.call("getLocaleCode", &[])?;
        this.get("contactEmailManager")?.call(
            "sendContactRequest",
            &[
                &data,
                &Value::from(php_array![contact_email.clone()]),
                &channel,
                &locale_code,
            ],
        )?;
        let success_message = this.call(
            "getSyliusAttribute",
            &[
                request,
                &Value::from("success_flash"),
                &Value::from("sylius.contact.request_success"),
            ],
        )?;
        flash_bag = request
            .call("getSession", &[])?
            .call("getBag", &[&Value::from("flashes")])?;
        flash_bag.call("add", &[&Value::from("success"), &success_message])?;
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this.get("router")?.call("generate", &[&redirect_route])?],
        );
    }
    let template = this.call(
        "getSyliusAttribute",
        &[
            request,
            &Value::from("template"),
            &Value::from("@SyliusShop/contact/contact_request.html.twig"),
        ],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this.get("templatingEngine")?.call(
            "render",
            &[
                &template,
                &Value::from(php_array!["form" => form.call("createView", &[])?]),
            ],
        )?],
    )
}

/// `getSyliusAttribute()`.
fn get_sylius_attribute(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let attribute_name = &args[1];
    let default = &args[2];
    let attributes = request.get("attributes")?.call(
        "get",
        &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
    )?;
    Ok(match attributes.item(attribute_name)? {
        Value::Null => default.clone(),
        value => value,
    })
}

/// `getFormOptions()`.
fn get_form_options(this: &Value, _: &[Value]) -> Outcome {
    let customer = this.get("customerContext")?.call("getCustomer", &[])?;
    if customer.is_null() {
        return Ok(Value::from(PhpArray::new()));
    }
    Ok(Value::from(
        php_array!["email" => customer.call("getEmail", &[])?],
    ))
}
