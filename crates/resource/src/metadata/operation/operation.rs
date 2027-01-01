//! `Operation`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Operation.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Metadata\Operation";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .import(&["Stringable"])
        .property("private ?ResourceMetadata $resource = null")
        .property("protected $provider")
        .property("protected $processor")
        .property("protected $responder")
        .property("protected $repository")
        .property("protected ?string $template")
        .property("protected ?string $shortName")
        .property("protected ?string $name")
        .property("protected ?string $repositoryMethod")
        .property("protected ?array $repositoryArguments")
        .property("protected ?bool $read")
        .property("protected ?bool $write")
        .property("protected ?bool $validate")
        .property("protected ?bool $deserialize")
        .property("protected ?bool $serialize")
        .property("protected ?string $formType")
        .property("protected ?array $formOptions")
        .property("protected ?array $normalizationContext")
        .property("protected ?array $denormalizationContext")
        .property("protected ?array $validationContext")
        .property("protected ?string $eventShortName")
        .property("protected ?string $notificationMessage")
        .property("protected string|Stringable|null $security")
        .property("protected ?string $securityMessage")
        .method(
            "__construct(\
                 ?string $template = null, ?string $shortName = null, ?string $name = null, \
                 string|callable|null $provider = null, string|callable|null $processor = null, \
                 string|callable|null $responder = null, string|callable|null $repository = \
                 null, ?string $repositoryMethod = null, ?array $repositoryArguments = null, \
                 ?bool $read = null, ?bool $write = null, ?bool $validate = null, ?bool \
                 $deserialize = null, ?bool $serialize = null, ?string $formType = null, ?array \
                 $formOptions = null, ?array $normalizationContext = null, ?array \
                 $denormalizationContext = null, ?array $validationContext = null, ?string \
                 $eventShortName = null, ?string $notificationMessage = null, \
                 string|Stringable|null $security = null, ?string $securityMessage = null)",
            constructor,
        )
        .getter("getResource(): ?ResourceMetadata", "resource")
        .method(
            "withResource(ResourceMetadata $resource): self",
            with_resource,
        )
        .getter("getTemplate(): ?string", "template")
        .method("withTemplate(string $template): self", with_template)
        .getter("getName(): ?string", "name")
        .method("withName(string $name): self", with_name)
        .getter("getShortName(): ?string", "shortName")
        .method("withShortName(string $shortName): self", with_short_name)
        .getter("getProvider(): callable|string|null", "provider")
        .method(
            "withProvider(string|callable|null $provider): self",
            with_provider,
        )
        .getter("getProcessor(): callable|string|null", "processor")
        .method(
            "withProcessor(string|callable|null $processor): self",
            with_processor,
        )
        .getter("getResponder(): callable|string|null", "responder")
        .method(
            "withResponder(string|callable|null $responder): self",
            with_responder,
        )
        .getter("getRepository(): callable|string|null", "repository")
        .method(
            "withRepository(string|callable|null $repository): self",
            with_repository,
        )
        .getter("getRepositoryMethod(): ?string", "repositoryMethod")
        .method(
            "withRepositoryMethod(string $repositoryMethod): self",
            with_repository_method,
        )
        .getter("getRepositoryArguments(): ?array", "repositoryArguments")
        .method(
            "withRepositoryArguments(array $repositoryArguments): self",
            with_repository_arguments,
        )
        .getter("canRead(): ?bool", "read")
        .method("withRead(bool $read): self", with_read)
        .getter("canWrite(): ?bool", "write")
        .method("withWrite(bool $write): self", with_write)
        .getter("canValidate(): ?bool", "validate")
        .method("withValidate(bool $validate): self", with_validate)
        .getter("canDeserialize(): ?bool", "deserialize")
        .method("withDeserialize(bool $deserialize): self", with_deserialize)
        .getter("canSerialize(): ?bool", "serialize")
        .method("withSerialize(bool $serialize): self", with_serialize)
        .getter("getFormType(): ?string", "formType")
        .method("withFormType(string $formType): self", with_form_type)
        .getter("getFormOptions(): ?array", "formOptions")
        .method(
            "withFormOptions(array $formOptions): self",
            with_form_options,
        )
        .getter("getNormalizationContext(): ?array", "normalizationContext")
        .method(
            "withNormalizationContext(?array $normalizationContext): self",
            with_normalization_context,
        )
        .getter(
            "getDenormalizationContext(): ?array",
            "denormalizationContext",
        )
        .method(
            "withDenormalizationContext(?array $denormalizationContext): self",
            with_denormalization_context,
        )
        .getter("getValidationContext(): ?array", "validationContext")
        .method(
            "withValidationContext(?array $validationContext): self",
            with_validation_context,
        )
        .getter("getEventShortName(): ?string", "eventShortName")
        .method(
            "withEventShortName(string $eventShortName): self",
            with_event_short_name,
        )
        .getter("getNotificationMessage(): ?string", "notificationMessage")
        .method(
            "withNotificationMessage(string $notificationMessage): self",
            with_notification_message,
        )
        .method("getSecurity(): ?string", get_security)
        .method(
            "withSecurity(string|Stringable|null $security): static",
            with_security,
        )
        .getter("getSecurityMessage(): ?string", "securityMessage")
        .method(
            "withSecurityMessage(?string $securityMessage): static",
            with_security_message,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("template", args[0].clone())?;
    this.set("shortName", args[1].clone())?;
    this.set("name", args[2].clone())?;
    this.set("repositoryMethod", args[7].clone())?;
    this.set("repositoryArguments", args[8].clone())?;
    this.set("read", args[9].clone())?;
    this.set("write", args[10].clone())?;
    this.set("validate", args[11].clone())?;
    this.set("deserialize", args[12].clone())?;
    this.set("serialize", args[13].clone())?;
    this.set("formType", args[14].clone())?;
    this.set("formOptions", args[15].clone())?;
    this.set("normalizationContext", args[16].clone())?;
    this.set("denormalizationContext", args[17].clone())?;
    this.set("validationContext", args[18].clone())?;
    this.set("eventShortName", args[19].clone())?;
    this.set("notificationMessage", args[20].clone())?;
    this.set("security", args[21].clone())?;
    this.set("securityMessage", args[22].clone())?;
    let provider = &args[3];
    let processor = &args[4];
    let responder = &args[5];
    let repository = &args[6];
    this.set("provider", provider.clone())?;
    this.set("processor", processor.clone())?;
    this.set("responder", responder.clone())?;
    this.set("repository", repository.clone())?;
    Ok(Value::Null)
}

/// `withResource()`.
fn with_resource(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let self_ = php::clone(this)?;
    self_.set("resource", resource.clone())?;
    Ok(self_)
}

/// `withTemplate()`.
fn with_template(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let self_ = php::clone(this)?;
    self_.set("template", template.clone())?;
    Ok(self_)
}

/// `withName()`.
fn with_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("name", name.clone())?;
    Ok(self_)
}

/// `withShortName()`.
fn with_short_name(this: &Value, args: &[Value]) -> Outcome {
    let short_name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("shortName", short_name.clone())?;
    Ok(self_)
}

/// `withProvider()`.
fn with_provider(this: &Value, args: &[Value]) -> Outcome {
    let provider = &args[0];
    let self_ = php::clone(this)?;
    self_.set("provider", provider.clone())?;
    Ok(self_)
}

/// `withProcessor()`.
fn with_processor(this: &Value, args: &[Value]) -> Outcome {
    let processor = &args[0];
    let self_ = php::clone(this)?;
    self_.set("processor", processor.clone())?;
    Ok(self_)
}

/// `withResponder()`.
fn with_responder(this: &Value, args: &[Value]) -> Outcome {
    let responder = &args[0];
    let self_ = php::clone(this)?;
    self_.set("responder", responder.clone())?;
    Ok(self_)
}

/// `withRepository()`.
fn with_repository(this: &Value, args: &[Value]) -> Outcome {
    let repository = &args[0];
    let self_ = php::clone(this)?;
    self_.set("repository", repository.clone())?;
    Ok(self_)
}

/// `withRepositoryMethod()`.
fn with_repository_method(this: &Value, args: &[Value]) -> Outcome {
    let repository_method = &args[0];
    let self_ = php::clone(this)?;
    self_.set("repositoryMethod", repository_method.clone())?;
    Ok(self_)
}

/// `withRepositoryArguments()`.
fn with_repository_arguments(this: &Value, args: &[Value]) -> Outcome {
    let repository_arguments = &args[0];
    let self_ = php::clone(this)?;
    self_.set("repositoryArguments", repository_arguments.clone())?;
    Ok(self_)
}

/// `withRead()`.
fn with_read(this: &Value, args: &[Value]) -> Outcome {
    let read = &args[0];
    let self_ = php::clone(this)?;
    self_.set("read", read.clone())?;
    Ok(self_)
}

/// `withWrite()`.
fn with_write(this: &Value, args: &[Value]) -> Outcome {
    let write = &args[0];
    let self_ = php::clone(this)?;
    self_.set("write", write.clone())?;
    Ok(self_)
}

/// `withValidate()`.
fn with_validate(this: &Value, args: &[Value]) -> Outcome {
    let validate = &args[0];
    let self_ = php::clone(this)?;
    self_.set("validate", validate.clone())?;
    Ok(self_)
}

/// `withDeserialize()`.
fn with_deserialize(this: &Value, args: &[Value]) -> Outcome {
    let deserialize = &args[0];
    let self_ = php::clone(this)?;
    self_.set("deserialize", deserialize.clone())?;
    Ok(self_)
}

/// `withSerialize()`.
fn with_serialize(this: &Value, args: &[Value]) -> Outcome {
    let serialize = &args[0];
    let self_ = php::clone(this)?;
    self_.set("serialize", serialize.clone())?;
    Ok(self_)
}

/// `withFormType()`.
fn with_form_type(this: &Value, args: &[Value]) -> Outcome {
    let form_type = &args[0];
    let self_ = php::clone(this)?;
    self_.set("formType", form_type.clone())?;
    Ok(self_)
}

/// `withFormOptions()`.
fn with_form_options(this: &Value, args: &[Value]) -> Outcome {
    let form_options = &args[0];
    let self_ = php::clone(this)?;
    self_.set("formOptions", form_options.clone())?;
    Ok(self_)
}

/// `withNormalizationContext()`.
fn with_normalization_context(this: &Value, args: &[Value]) -> Outcome {
    let normalization_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("normalizationContext", normalization_context.clone())?;
    Ok(self_)
}

/// `withDenormalizationContext()`.
fn with_denormalization_context(this: &Value, args: &[Value]) -> Outcome {
    let denormalization_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("denormalizationContext", denormalization_context.clone())?;
    Ok(self_)
}

/// `withValidationContext()`.
fn with_validation_context(this: &Value, args: &[Value]) -> Outcome {
    let validation_context = &args[0];
    let self_ = php::clone(this)?;
    self_.set("validationContext", validation_context.clone())?;
    Ok(self_)
}

/// `withEventShortName()`.
fn with_event_short_name(this: &Value, args: &[Value]) -> Outcome {
    let event_short_name = &args[0];
    let self_ = php::clone(this)?;
    self_.set("eventShortName", event_short_name.clone())?;
    Ok(self_)
}

/// `withNotificationMessage()`.
fn with_notification_message(this: &Value, args: &[Value]) -> Outcome {
    let notification_message = &args[0];
    let self_ = php::clone(this)?;
    self_.set("notificationMessage", notification_message.clone())?;
    Ok(self_)
}

/// `getSecurity()`.
fn get_security(this: &Value, _: &[Value]) -> Outcome {
    Ok(if this.get("security")?.is_a("Stringable") {
        php::strval(&this.get("security")?)?
    } else {
        this.get("security")?
    })
}

/// `withSecurity()`.
fn with_security(this: &Value, args: &[Value]) -> Outcome {
    let security = &args[0];
    let self_ = php::clone(this)?;
    self_.set("security", security.clone())?;
    Ok(self_)
}

/// `withSecurityMessage()`.
fn with_security_message(this: &Value, args: &[Value]) -> Outcome {
    let security_message = &args[0];
    let self_ = php::clone(this)?;
    self_.set("securityMessage", security_message.clone())?;
    Ok(self_)
}
