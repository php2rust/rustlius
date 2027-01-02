//! `DynamicFormBuilder`: a form builder with fields that depend on the
//! values of other fields.
//!
//! Upstream: symfonycasts/dynamic-forms src/DynamicFormBuilder.php

use php_class::prelude::*;
use symfony_form::extension::core::types::hidden_type;
use symfony_form::form_events;

use crate::dependent_field_config;

/// The name of the class.
pub const CLASS: &str = r"Symfonycasts\DynamicForms\DynamicFormBuilder";

/// The hidden field that keeps the error of a field that is gone.
const DYNAMIC_ERROR: &str = "__dynamic_error";

/// The methods that change the inner builder and give `$this`.
const CHANGES: [&str; 29] = [
    "add($child, ?string $type = null, array $options = []): static",
    "remove(string $name): static",
    "addEventListener(string $eventName, callable $listener, int $priority = 0): static",
    "addEventSubscriber(EventSubscriberInterface $subscriber): static",
    "addViewTransformer(DataTransformerInterface $viewTransformer, bool $forcePrepend = false): static",
    "resetViewTransformers(): static",
    "addModelTransformer(DataTransformerInterface $modelTransformer, bool $forceAppend = false): static",
    "resetModelTransformers(): static",
    "setAttribute(string $name, mixed $value): static",
    "setAttributes(array $attributes): static",
    "setDataMapper(?DataMapperInterface $dataMapper = null): static",
    "setDisabled(bool $disabled): static",
    "setEmptyData(mixed $emptyData): static",
    "setErrorBubbling(bool $errorBubbling): static",
    "setInheritData(bool $inheritData): static",
    "setMapped(bool $mapped): static",
    "setMethod(string $method): static",
    "setPropertyPath($propertyPath): static",
    "setRequired(bool $required): static",
    "setAction(?string $action): static",
    "setCompound(bool $compound): static",
    "setDataLocked(bool $locked): static",
    "setFormFactory(FormFactoryInterface $formFactory): static",
    "setType(?ResolvedFormTypeInterface $type): static",
    "setRequestHandler(?RequestHandlerInterface $requestHandler): static",
    "setByReference(bool $byReference): static",
    "setData(mixed $data): static",
    "setAutoInitialize(bool $initialize): static",
    "setIsEmptyCallback(?callable $isEmptyCallback): static",
];

/// The methods that give what the inner builder gives.
const READS: [&str; 37] = [
    "count(): int",
    "create(string $name, ?string $type = null, array $options = []): FormBuilderInterface",
    "get(string $name): FormBuilderInterface",
    "has(string $name): bool",
    "all(): array",
    "getForm(): FormInterface",
    "getAttribute(string $name, mixed $default = null): mixed",
    "hasAttribute(string $name): bool",
    "getAttributes(): array",
    "getDataMapper(): ?DataMapperInterface",
    "getEventDispatcher(): EventDispatcherInterface",
    "getName(): string",
    "getPropertyPath(): ?PropertyPathInterface",
    "getRequestHandler(): RequestHandlerInterface",
    "getType(): ResolvedFormTypeInterface",
    "getFormConfig(): FormConfigInterface",
    "getMapped(): bool",
    "getByReference(): bool",
    "getInheritData(): bool",
    "getCompound(): bool",
    "getViewTransformers(): array",
    "getModelTransformers(): array",
    "getRequired(): bool",
    "getDisabled(): bool",
    "getErrorBubbling(): bool",
    "getEmptyData(): mixed",
    "getData(): mixed",
    "getDataClass(): ?string",
    "getDataLocked(): bool",
    "getFormFactory(): FormFactoryInterface",
    "getAction(): string",
    "getMethod(): string",
    "getAutoInitialize(): bool",
    "getOptions(): array",
    "hasOption(string $name): bool",
    "getOption(string $name, mixed $default = null): mixed",
    "getIsEmptyCallback(): ?callable",
];

/// Registers the class.
pub fn declare() {
    let mut class = Class::new(CLASS)
        .implements(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            "IteratorAggregate",
        ])
        .import(&[
            r"Symfony\Component\EventDispatcher\EventDispatcherInterface",
            r"Symfony\Component\EventDispatcher\EventSubscriberInterface",
            r"Symfony\Component\Form\DataMapperInterface",
            r"Symfony\Component\Form\DataTransformerInterface",
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\Form\FormConfigInterface",
            r"Symfony\Component\Form\FormEvent",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
            r"Symfony\Component\Form\RequestHandlerInterface",
            r"Symfony\Component\Form\ResolvedFormTypeInterface",
            r"Symfony\Component\PropertyAccess\PropertyPathInterface",
        ])
        .property("private array $dependentFieldConfigs = []")
        .property("private FormInterface $form")
        .property("private array $preSetDataDependencyData = []")
        .property("private array $postSubmitDependencyData = []")
        .property("private FormBuilderInterface $builder")
        .method("__construct(FormBuilderInterface $builder)", constructor)
        .method(
            "addDependent(string $name, string|array $dependencies, callable $callback): self",
            add_dependent,
        )
        .method(
            "storePreSetDataDependencyData(FormEvent $event): void",
            store_pre_set_data_dependency_data,
        )
        .method(
            "storePostSubmitDependencyData(FormEvent $event): void",
            store_post_submit_dependency_data,
        )
        .method(
            "clearDataOnTransformationError(FormEvent $event): void",
            clear_data_on_transformation_error,
        )
        .getter("getIterator(): \\Traversable", "builder");
    for signature in CHANGES {
        class = class.method(signature, move |this: &Value, args: &[Value]| {
            forward(this, signature, args)?;
            Ok(this.clone())
        });
    }
    for signature in READS {
        class = class.method(signature, move |this: &Value, args: &[Value]| {
            forward(this, signature, args)
        });
    }
    class.register();
}

/// `$this->builder->$method(...)`, where `signature` starts with the name.
fn forward(this: &Value, signature: &str, args: &[Value]) -> Outcome {
    let name = signature.split('(').next().unwrap_or_default();
    let arguments: Vec<_> = args.iter().collect();
    this.get("builder")?.call(name, &arguments)
}

/// Adds a listener to `builder` that calls `listener` with `$this` and the
/// event.
fn listen(
    this: &Value,
    builder: &Value,
    event_name: &str,
    priority: i64,
    listener: fn(&Value, &Value) -> Outcome<()>,
) -> Outcome<()> {
    let this = this.clone();
    let listener = php::closure(move |args| listener(&this, &args[0]).map(|()| Value::Null));
    builder.call(
        "addEventListener",
        &[&event_name.into(), &listener, &priority.into()],
    )?;
    Ok(())
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    this.set("builder", builder.clone())?;
    listen(this, builder, form_events::PRE_SET_DATA, 100, start)?;
    listen(this, builder, form_events::POST_SUBMIT, 0, |this, _| {
        this.set("postSubmitDependencyData", PhpArray::new())
    })?;
    // guarantee later than core ValidationListener
    listen(
        this,
        builder,
        form_events::POST_SUBMIT,
        -1,
        |this, event| {
            this.call("clearDataOnTransformationError", &[event])
                .map(drop)
        },
    )?;
    Ok(Value::Null)
}

/// The start of each form: its listeners and its hidden error field.
fn start(this: &Value, event: &Value) -> Outcome<()> {
    let form = event.call("getForm", &[])?;
    this.set("form", form.clone())?;
    this.set("preSetDataDependencyData", PhpArray::new())?;
    initialize_listeners(this, None)?;
    // A fake hidden field where we can "store" an error if a dependent form
    // field is suddenly invalid because its previous data was invalid
    // and a field it depends on just changed (e.g. user selected "Michigan"
    // as a state, then the user changed "Country" from "USA" to "Mexico"
    // and so now "Michigan" is invalid). In this case, we clear the error
    // on the actual field, but store a "fake" error here, which won't be
    // rendered, but will prevent the form from being valid.
    let name = Value::from(DYNAMIC_ERROR);
    if !form.call("has", &[&name])?.is_truthy() {
        let options = php_array!["mapped" => false, "error_bubbling" => false];
        form.call("add", &[&name, &hidden_type::CLASS.into(), &options.into()])?;
    }
    Ok(())
}

/// `addDependent()`.
fn add_dependent(this: &Value, args: &[Value]) -> Outcome {
    let dependencies = match &args[1] {
        Value::Array(dependencies) => dependencies.clone(),
        dependency => PhpArray::list([dependency.clone()]),
    };
    let arguments = [&args[0], &dependencies.into(), &args[2]];
    let config = construct(dependent_field_config::CLASS, &arguments)?;
    this.assign_item("dependentFieldConfigs", &[None], config)?;
    Ok(this.clone())
}

/// `storePreSetDataDependencyData()`.
fn store_pre_set_data_dependency_data(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let dependency = event.call("getForm", &[])?.call("getName", &[])?;
    let data = event.call("getData", &[])?;
    this.assign_item("preSetDataDependencyData", &[Some(dependency)], data)?;
    let available = this.get("preSetDataDependencyData")?;
    execute_ready_callbacks(this, &available, form_events::PRE_SET_DATA)
}

/// `storePostSubmitDependencyData()`.
fn store_post_submit_dependency_data(this: &Value, args: &[Value]) -> Outcome {
    let form = args[0].call("getForm", &[])?;
    let (dependency, data) = (form.call("getName", &[])?, form.call("getData", &[])?);
    this.assign_item("postSubmitDependencyData", &[Some(dependency)], data)?;
    let available = this.get("postSubmitDependencyData")?;
    execute_ready_callbacks(this, &available, form_events::POST_SUBMIT)
}

/// `clearDataOnTransformationError()`.
fn clear_data_on_transformation_error(this: &Value, args: &[Value]) -> Outcome {
    let form = args[0].call("getForm", &[])?;
    let mut transformation_errors_cleared = false;
    for (_, config) in this.get("dependentFieldConfigs")?.pairs()? {
        let name = config.get("name")?;
        if !form.call("has", &[&name])?.is_truthy() {
            continue;
        }
        let sub_form = form.call("get", &[&name])?;
        if sub_form.call("getTransformationFailure", &[])?.is_truthy()
            && sub_form.is_a(r"Symfony\Component\Form\ClearableErrorsInterface")
        {
            sub_form.call("clearErrors", &[])?;
            transformation_errors_cleared = true;
        }
    }
    if transformation_errors_cleared {
        // We've cleared the error, but the bad data remains on the field.
        // We need to make sure that the form doesn't submit successfully,
        // but we also don't want to render a validation error on any field.
        // So, we jam the error into a hidden field, which doesn't render errors.
        let hidden = form.call("get", &[&DYNAMIC_ERROR.into()])?;
        if hidden.call("isValid", &[])?.is_truthy() {
            let message = Value::from("Some dynamic fields have errors.");
            let error = construct(r"Symfony\Component\Form\FormError", &[&message])?;
            hidden.call("addError", &[&error])?;
        }
    }
    Ok(Value::Null)
}

/// `executeReadyCallbacks()`.
fn execute_ready_callbacks(this: &Value, available: &Value, event_name: &str) -> Outcome {
    let event_name = Value::from(event_name);
    for (_, config) in this.get("dependentFieldConfigs")?.pairs()? {
        let ready = config.call("isReady", &[available, &event_name])?;
        if !ready.is_truthy() {
            continue;
        }
        let field = config.call("execute", &[available, &event_name])?;
        let (name, form) = (config.get("name")?, this.get("form")?);
        if !field.call("shouldBeAdded", &[])?.is_truthy() {
            form.call("remove", &[&name])?;
            continue;
        }
        let builder = this.get("builder")?;
        let (type_, options) = (field.call("getType", &[])?, field.call("getOptions", &[])?);
        builder.call("add", &[&name, &type_, &options])?;
        initialize_listeners(this, Some(&name))?;
        // auto initialize mimics FormBuilder::getForm() behavior
        let child = builder.call("get", &[&name])?;
        child.call("setAutoInitialize", &[&false.into()])?;
        form.call("add", &[&child.call("getForm", &[])?])?;
    }
    Ok(Value::Null)
}

/// `initializeListeners()`: for each field that others depend on, or only
/// for the field `considered`.
fn initialize_listeners(this: &Value, considered: Option<&Value>) -> Outcome<()> {
    let builder = this.get("builder")?;
    let mut registered: Vec<Value> = Vec::new();
    for (_, config) in this.get("dependentFieldConfigs")?.pairs()? {
        for (_, dependency) in config.get("dependencies")?.pairs()? {
            if considered.is_some_and(|name| !loose(name, &dependency)) {
                continue;
            }
            // skip dependencies that are possibly not *yet* part of the form
            if !builder.call("has", &[&dependency])?.is_truthy()
                || registered.iter().any(|known| loose(known, &dependency))
            {
                continue;
            }
            let field = builder.call("get", &[&dependency])?;
            registered.push(dependency);
            listen(this, &field, form_events::PRE_SET_DATA, 0, |this, event| {
                this.call("storePreSetDataDependencyData", &[event])
                    .map(drop)
            })?;
            listen(this, &field, form_events::POST_SUBMIT, 0, |this, event| {
                this.call("storePostSubmitDependencyData", &[event])
                    .map(drop)
            })?;
        }
    }
    Ok(())
}
