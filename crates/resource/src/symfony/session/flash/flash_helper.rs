//! `FlashHelper`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Session/Flash/FlashHelper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Session\Flash\FlashHelper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Symfony\Session\Flash\FlashHelperInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\ResourceMetadata",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private TranslatorInterface $translator")
        .method("__construct(TranslatorInterface $translator)", constructor)
        .method(
            "addSuccessFlash(\
                 Operation $operation, Context $context, ?string $message = null): void",
            add_success_flash,
        )
        .method(
            "addErrorFlash(Operation $operation, Context $context, ?string $message = null): void",
            add_error_flash,
        )
        .method(
            "addFlashFromEvent(GenericEvent $event, Context $context): void",
            add_flash_from_event,
        )
        .method(
            "private addFlashFromOperation(\
                 Operation $operation, Context $context, string $type, ?string $message): void",
            add_flash_from_operation,
        )
        .method(
            "private buildEventMessage(GenericEvent $event): string",
            build_event_message,
        )
        .method(
            "private buildOperationMessage(Operation $operation, string $type): string",
            build_operation_message,
        )
        .method(
            "private addFlash(string $message, string $type, Context $context): void",
            add_flash,
        )
        .method(
            "private getTranslationParameters(Operation $operation): array",
            get_translation_parameters,
        )
        .method(
            "private getTranslationKeys(\
                 ResourceMetadata $resource, Operation $operation, string $type): iterable",
            get_translation_keys,
        )
        .method(
            "private getGenericOperationType(Operation $operation): ?string",
            get_generic_operation_type,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("translator", args[0].clone())?;
    Ok(Value::Null)
}

/// `addSuccessFlash()`.
fn add_success_flash(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let message = &args[2];
    this.call(
        "addFlashFromOperation",
        &[operation, context, &Value::from("success"), message],
    )?;
    Ok(Value::Null)
}

/// `addErrorFlash()`.
fn add_error_flash(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let message = &args[2];
    this.call(
        "addFlashFromOperation",
        &[operation, context, &Value::from("error"), message],
    )?;
    Ok(Value::Null)
}

/// `addFlashFromEvent()`.
fn add_flash_from_event(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let context = &args[1];
    let message = this.call("buildEventMessage", &[event])?;
    this.call(
        "addFlash",
        &[&message, &event.call("getMessageType", &[])?, context],
    )?;
    Ok(Value::Null)
}

/// `addFlashFromOperation()`.
fn add_flash_from_operation(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let context = &args[1];
    let type_ = &args[2];
    let mut message = args[3].clone();
    if message.is_null() {
        message = this.call("buildOperationMessage", &[operation, type_])?;
    }
    this.call("addFlash", &[&message, type_, context])?;
    Ok(Value::Null)
}

/// `buildEventMessage()`.
fn build_event_message(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let message = event.call("getMessage", &[])?;
    let parameters = event.call("getMessageParameters", &[])?;
    if !this
        .get("translator")?
        .is_a(r"Symfony\Component\Translation\TranslatorBagInterface")
    {
        return this
            .get("translator")?
            .call("trans", &[&message, &parameters, &Value::from("flashes")]);
    }
    if this
        .get("translator")?
        .call("getCatalogue", &[])?
        .call("has", &[&message, &Value::from("flashes")])?
        .is_truthy()
    {
        return this
            .get("translator")?
            .call("trans", &[&message, &parameters, &Value::from("flashes")]);
    }
    Ok(message)
}

/// `buildOperationMessage()`.
fn build_operation_message(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let type_ = &args[1];
    let resource = operation.call("getResource", &[])?;
    assert::not_null(&[&resource])?;
    let translation_keys = php::iterator_to_array(&[
        &this.call("getTranslationKeys", &[&resource, operation, type_])?
    ])?;
    let first_translation_key = php::reset(&[&translation_keys])?;
    let parameters = this.call("getTranslationParameters", &[operation])?;
    let notification_message = operation.call("getNotificationMessage", &[])?;
    if same(&Value::from("success"), type_) && !notification_message.is_null() {
        if this
            .get("translator")?
            .is_a(r"Symfony\Component\Translation\TranslatorBagInterface")
            && !this
                .get("translator")?
                .call("getCatalogue", &[])?
                .call("has", &[&notification_message, &Value::from("flashes")])?
                .is_truthy()
        {
            return Ok(notification_message);
        }
        return this.get("translator")?.call(
            "trans",
            &[&notification_message, &parameters, &Value::from("flashes")],
        );
    }
    if !this
        .get("translator")?
        .is_a(r"Symfony\Component\Translation\TranslatorBagInterface")
    {
        return this.get("translator")?.call(
            "trans",
            &[&first_translation_key, &parameters, &Value::from("flashes")],
        );
    }
    for (_, translation_key) in translation_keys.pairs()? {
        if this
            .get("translator")?
            .call("getCatalogue", &[])?
            .call("has", &[&translation_key, &Value::from("flashes")])?
            .is_truthy()
        {
            return this.get("translator")?.call(
                "trans",
                &[&translation_key, &parameters, &Value::from("flashes")],
            );
        }
    }
    this.get("translator")?.call(
        "trans",
        &[&first_translation_key, &parameters, &Value::from("flashes")],
    )
}

/// `addFlash()`.
fn add_flash(_: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    let type_ = &args[1];
    let context = &args[2];
    let request = match context.call(
        "get",
        &[&Value::from(
            r"Sylius\Resource\Context\Option\RequestOption",
        )],
    )? {
        Value::Null => Value::Null,
        object => object.call("request", &[])?,
    };
    if request.is_null() {
        return Ok(Value::Null);
    }
    let flash_bag = request
        .call("getSession", &[])?
        .call("getBag", &[&Value::from("flashes")])?;
    flash_bag.call("add", &[type_, message])?;
    Ok(Value::Null)
}

/// `getTranslationParameters()`.
fn get_translation_parameters(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let resource = operation.call("getResource", &[])?;
    if resource.is_null() {
        return Ok(Value::from(PhpArray::new()));
    }
    let humanized_name = php::ucfirst(&[&call_static(
        r"Sylius\Resource\Humanizer\StringHumanizer",
        "humanize",
        &[&match resource.call("getName", &[])? {
            Value::Null => "".into(),
            value => value,
        }],
    )?])?;
    if operation.is_a(r"Sylius\Resource\Metadata\BulkOperationInterface") {
        let humanized_plural_name = php::ucfirst(&[&call_static(
            r"Sylius\Resource\Humanizer\StringHumanizer",
            "humanize",
            &[&match resource.call("getPluralName", &[])? {
                Value::Null => "".into(),
                value => value,
            }],
        )?])?;
        return Ok(Value::from(
            php_array!["%resource%" => humanized_name.clone(), "%resources%" => humanized_plural_name.clone()],
        ));
    }
    Ok(Value::from(
        php_array!["%resource%" => humanized_name.clone()],
    ))
}

/// `getTranslationKeys()`.
fn get_translation_keys(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let operation = &args[1];
    let type_ = &args[2];
    let mut yielded = Value::from(PhpArray::new());
    let application_name = match resource.call("getApplicationName", &[])? {
        Value::Null => "".into(),
        value => value,
    };
    let resource_name = match resource.call("getName", &[])? {
        Value::Null => "".into(),
        value => value,
    };
    let operation_short_name = match operation.call("getShortName", &[])? {
        Value::Null => "".into(),
        value => value,
    };
    let translation_key_suffix = if same(&Value::from("error"), type_) {
        "_error".into()
    } else {
        "".into()
    };
    php::assign(
        &mut yielded,
        &[None],
        php::sprintf(&[
            &Value::from("%s.%s.%s%s"),
            &application_name,
            &resource_name,
            &operation_short_name,
            &translation_key_suffix,
        ])?,
    )?;
    let generic_operation_type = this.call("getGenericOperationType", &[operation])?;
    if !same(&generic_operation_type, &operation_short_name) {
        php::assign(
            &mut yielded,
            &[None],
            php::sprintf(&[
                &Value::from("%s.%s.%s%s"),
                &application_name,
                &resource_name,
                &generic_operation_type,
                &translation_key_suffix,
            ])?,
        )?;
    }
    php::assign(
        &mut yielded,
        &[None],
        php::sprintf(&[
            &Value::from("sylius.resource.%s%s"),
            &operation_short_name,
            &translation_key_suffix,
        ])?,
    )?;
    if !same(&generic_operation_type, &operation_short_name) {
        php::assign(
            &mut yielded,
            &[None],
            php::sprintf(&[
                &Value::from("sylius.resource.%s%s"),
                &generic_operation_type,
                &translation_key_suffix,
            ])?,
        )?;
    }
    Ok(yielded)
}

/// `getGenericOperationType()`.
fn get_generic_operation_type(_: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    if operation.is_a(r"Sylius\Resource\Metadata\DeleteOperationInterface") {
        return Ok("delete".into());
    }
    if operation.is_a(r"Sylius\Resource\Metadata\CreateOperationInterface") {
        return Ok("create".into());
    }
    if operation.is_a(r"Sylius\Resource\Metadata\UpdateOperationInterface") {
        return Ok("update".into());
    }
    Ok(Value::Null)
}
