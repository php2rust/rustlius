//! `FlashHelper`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/FlashHelper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\FlashHelper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\FlashHelperInterface"])
        .import(&[
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private $requestStack")
        .property("private TranslatorInterface $translator")
        .property("private string $defaultLocale")
        .method(
            "__construct($requestStack, TranslatorInterface $translator, string $defaultLocale)",
            constructor,
        )
        .method(
            "addSuccessFlash(\
                 RequestConfiguration $requestConfiguration, string $actionName, \
                 ?ResourceInterface $resource = null): void",
            add_success_flash,
        )
        .method(
            "addErrorFlash(RequestConfiguration $requestConfiguration, string $actionName): void",
            add_error_flash,
        )
        .method(
            "addFlashFromEvent(\
                 RequestConfiguration $requestConfiguration, GenericEvent $event): void",
            add_flash_from_event,
        )
        .method(
            "private addFlashWithType(\
                 RequestConfiguration $requestConfiguration, string $actionName, string $type): \
                 void",
            add_flash_with_type,
        )
        .method(
            "private addFlash(string $type, string $message, array $parameters = []): void",
            add_flash,
        )
        .method(
            "private prepareMessage(string $message, array $parameters): array",
            prepare_message,
        )
        .method(
            "private getResourceMessage(string $actionName): string",
            get_resource_message,
        )
        .method(
            "private isTranslationDefined(\
                 string $message, string $locale, array $parameters): bool",
            is_translation_defined,
        )
        .method(
            "private getParametersWithName(\
                 MetadataInterface $metadata, string $actionName): array",
            get_parameters_with_name,
        )
        .method(
            "private translateResourceName(string $resourceName, string $fallback): string",
            translate_resource_name,
        )
        .method(
            "private convertToSnakeCase(string $input): string",
            convert_to_snake_case,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let request_stack = &args[0];
    let translator = &args[1];
    let default_locale = &args[2];
    if !request_stack.is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface")
        && !request_stack.is_a(r"Symfony\Component\HttpFoundation\RequestStack")
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("The first argument of \"%s\" should be instance of \"%s\" or \"%s\""),
                &Value::from(r"Sylius\Bundle\ResourceBundle\Controller\FlashHelper::__construct"),
                &Value::from(r"Symfony\Component\HttpFoundation\Session\SessionInterface"),
                &Value::from(r"Symfony\Component\HttpFoundation\RequestStack"),
            ])?],
        )?);
    }
    if request_stack.is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface") {
        php::trigger_deprecation(&[
            &Value::from("sylius/resource-bundle"),
            &Value::from("1.10"),
            &Value::from(
                "Passing an instance of \"%s\" as the first constructor argument for \"%s\" is \
                 deprecated and will not be supported in 2.0. Pass an instance of \"%s\" \
                 instead.",
            ),
            &Value::from(r"Symfony\Component\HttpFoundation\Session\SessionInterface"),
            &Value::from(r"Sylius\Bundle\ResourceBundle\Controller\FlashHelper"),
            &Value::from(r"Symfony\Component\HttpFoundation\RequestStack"),
        ])?;
    }
    this.set("requestStack", request_stack.clone())?;
    this.set("translator", translator.clone())?;
    this.set("defaultLocale", default_locale.clone())?;
    Ok(Value::Null)
}

/// `addSuccessFlash()`.
fn add_success_flash(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let action_name = &args[1];
    this.call(
        "addFlashWithType",
        &[request_configuration, action_name, &Value::from("success")],
    )?;
    Ok(Value::Null)
}

/// `addErrorFlash()`.
fn add_error_flash(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let action_name = &args[1];
    this.call(
        "addFlashWithType",
        &[request_configuration, action_name, &Value::from("error")],
    )?;
    Ok(Value::Null)
}

/// `addFlashFromEvent()`.
fn add_flash_from_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[1];
    this.call(
        "addFlash",
        &[
            &event.call("getMessageType", &[])?,
            &event.call("getMessage", &[])?,
            &event.call("getMessageParameters", &[])?,
        ],
    )?;
    Ok(Value::Null)
}

/// `addFlashWithType()`.
fn add_flash_with_type(this: &Value, args: &[Value]) -> Outcome {
    let request_configuration = &args[0];
    let action_name = &args[1];
    let type_ = &args[2];
    let metadata = request_configuration.call("getMetadata", &[])?;
    let parameters = this.call("getParametersWithName", &[&metadata, action_name])?;
    let message = php::strval(&request_configuration.call("getFlashMessage", &[action_name])?)?;
    if !message.is_truthy() {
        return Ok(Value::Null);
    }
    if this
        .call(
            "isTranslationDefined",
            &[&message, &this.get("defaultLocale")?, &parameters],
        )?
        .is_truthy()
    {
        if !this
            .get("translator")?
            .is_a(r"Symfony\Component\Translation\TranslatorBagInterface")
        {
            this.call("addFlash", &[type_, &message, &parameters])?;
            return Ok(Value::Null);
        }
        this.call("addFlash", &[type_, &message])?;
        return Ok(Value::Null);
    }
    this.call(
        "addFlash",
        &[
            type_,
            &this.call("getResourceMessage", &[action_name])?,
            &parameters,
        ],
    )?;
    Ok(Value::Null)
}

/// `addFlash()`.
#[expect(clippy::needless_late_init, reason = "the same steps as in PHP")]
fn add_flash(this: &Value, args: &[Value]) -> Outcome {
    let type_ = &args[0];
    let mut message = args[1].clone();
    let parameters = &args[2];
    let session;
    if parameters.is_truthy() {
        message = this.call("prepareMessage", &[&message, parameters])?;
    }
    if this
        .get("requestStack")?
        .is_a(r"Symfony\Component\HttpFoundation\Session\SessionInterface")
    {
        session = this.get("requestStack")?;
    } else {
        session = this.get("requestStack")?.call("getSession", &[])?;
    }
    let flash_bag = session.call("getBag", &[&Value::from("flashes")])?;
    flash_bag.call("add", &[type_, &message])?;
    Ok(Value::Null)
}

/// `prepareMessage()`.
fn prepare_message(_: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let parameters = &args[1];
    Ok(Value::from(
        php_array!["message" => message.clone(), "parameters" => parameters.clone()],
    ))
}

/// `getResourceMessage()`.
fn get_resource_message(_: &Value, args: &[Value]) -> Outcome {
    let action_name = &args[0];
    php::sprintf(&[&Value::from("sylius.resource.%s"), action_name])
}

/// `isTranslationDefined()`.
fn is_translation_defined(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let locale = &args[1];
    let parameters = &args[2];
    if this
        .get("translator")?
        .is_a(r"Symfony\Component\Translation\TranslatorBagInterface")
    {
        let default_catalogue = this.get("translator")?.call("getCatalogue", &[locale])?;
        return default_catalogue.call("has", &[message, &Value::from("flashes")]);
    }
    Ok(Value::from(!same(
        message,
        &this
            .get("translator")?
            .call("trans", &[message, parameters, &Value::from("flashes")])?,
    )))
}

/// `getParametersWithName()`.
fn get_parameters_with_name(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let action_name = &args[1];
    let resource_name;
    let fallback;
    if !same(
        &php::stripos(&[action_name, &Value::from("bulk")])?,
        &Value::from(false),
    ) {
        resource_name = metadata.call("getPluralName", &[])?;
        fallback = php::ucfirst(&[&resource_name])?;
        return Ok(Value::from(
            php_array!["%resources%" => this.call("translateResourceName", &[&resource_name, &fallback])?],
        ));
    }
    resource_name = metadata.call("getName", &[])?;
    fallback = php::ucfirst(&[&metadata.call("getHumanizedName", &[])?])?;
    Ok(Value::from(
        php_array!["%resource%" => this.call("translateResourceName", &[&resource_name, &fallback])?],
    ))
}

/// `translateResourceName()`.
fn translate_resource_name(this: &Value, args: &[Value]) -> Outcome {
    let resource_name = &args[0];
    let fallback = &args[1];
    let snake_case_name = this.call("convertToSnakeCase", &[resource_name])?;
    let translation_key = php::sprintf(&[
        &Value::from("%s%s"),
        &Value::from("sylius.ui."),
        &snake_case_name,
    ])?;
    let translated = this.get("translator")?.call(
        "trans",
        &[
            &translation_key,
            &Value::from(PhpArray::new()),
            &Value::from("messages"),
        ],
    )?;
    Ok(if same(&translated, &translation_key) {
        fallback.clone()
    } else {
        translated.clone()
    })
}

/// `convertToSnakeCase()`.
fn convert_to_snake_case(_: &Value, args: &[Value]) -> Outcome {
    let input = &args[0];
    php::strtolower(&[&php::strval(&php::preg_replace(&[
        &Value::from("/([a-z])([A-Z])/"),
        &Value::from("$1_$2"),
        input,
    ])?)?])
}
