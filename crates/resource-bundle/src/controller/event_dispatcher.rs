//! `EventDispatcher`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/EventDispatcher.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\EventDispatcher";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Controller\EventDispatcherInterface"])
        .import(&[
            r"Sylius\Resource\Model\ResourceInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        ])
        .property(
            r"private \Symfony\Contracts\EventDispatcher\EventDispatcherInterface $eventDispatcher",
        )
        .setter(
            "__construct(\
                 \\Symfony\\Contracts\\EventDispatcher\\EventDispatcherInterface \
                 $eventDispatcher)",
            "eventDispatcher",
        )
        .method(
            "dispatch(\
                 string $eventName, RequestConfiguration $requestConfiguration, \
                 ResourceInterface $resource): GenericEvent",
            dispatch,
        )
        .method(
            "dispatchMultiple(\
                 string $eventName, RequestConfiguration $requestConfiguration, $resources): \
                 GenericEvent",
            dispatch_multiple,
        )
        .method(
            "dispatchPreEvent(\
                 string $eventName, RequestConfiguration $requestConfiguration, \
                 ResourceInterface $resource): GenericEvent",
            dispatch_pre_event,
        )
        .method(
            "dispatchPostEvent(\
                 string $eventName, RequestConfiguration $requestConfiguration, \
                 ResourceInterface $resource): GenericEvent",
            dispatch_post_event,
        )
        .method(
            "dispatchInitializeEvent(\
                 string $eventName, RequestConfiguration $requestConfiguration, \
                 ResourceInterface $resource): GenericEvent",
            dispatch_initialize_event,
        )
        .register();
}

/// `dispatch()`.
fn dispatch(this: &Value, args: &[Value]) -> Outcome {
    let mut event_name = args[0].clone();
    let request_configuration = &args[1];
    let resource = &args[2];
    event_name = match request_configuration.call("getEvent", &[])? {
        value if value.is_truthy() => value,
        _ => event_name.clone(),
    };
    let metadata = request_configuration.call("getMetadata", &[])?;
    let event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[resource],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &event,
            &php::sprintf(&[
                &Value::from("%s.%s.%s"),
                &metadata.call("getApplicationName", &[])?,
                &metadata.call("getName", &[])?,
                &event_name,
            ])?,
        ],
    )?;
    Ok(event)
}

/// `dispatchMultiple()`.
fn dispatch_multiple(this: &Value, args: &[Value]) -> Outcome {
    let mut event_name = args[0].clone();
    let request_configuration = &args[1];
    let resources = &args[2];
    event_name = match request_configuration.call("getEvent", &[])? {
        value if value.is_truthy() => value,
        _ => event_name.clone(),
    };
    let metadata = request_configuration.call("getMetadata", &[])?;
    let event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[resources],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &event,
            &php::sprintf(&[
                &Value::from("%s.%s.%s"),
                &metadata.call("getApplicationName", &[])?,
                &metadata.call("getName", &[])?,
                &event_name,
            ])?,
        ],
    )?;
    Ok(event)
}

/// `dispatchPreEvent()`.
fn dispatch_pre_event(this: &Value, args: &[Value]) -> Outcome {
    let mut event_name = args[0].clone();
    let request_configuration = &args[1];
    let resource = &args[2];
    event_name = match request_configuration.call("getEvent", &[])? {
        value if value.is_truthy() => value,
        _ => event_name.clone(),
    };
    let metadata = request_configuration.call("getMetadata", &[])?;
    let event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[resource],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &event,
            &php::sprintf(&[
                &Value::from("%s.%s.pre_%s"),
                &metadata.call("getApplicationName", &[])?,
                &metadata.call("getName", &[])?,
                &event_name,
            ])?,
        ],
    )?;
    Ok(event)
}

/// `dispatchPostEvent()`.
fn dispatch_post_event(this: &Value, args: &[Value]) -> Outcome {
    let mut event_name = args[0].clone();
    let request_configuration = &args[1];
    let resource = &args[2];
    event_name = match request_configuration.call("getEvent", &[])? {
        value if value.is_truthy() => value,
        _ => event_name.clone(),
    };
    let metadata = request_configuration.call("getMetadata", &[])?;
    let event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[resource],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &event,
            &php::sprintf(&[
                &Value::from("%s.%s.post_%s"),
                &metadata.call("getApplicationName", &[])?,
                &metadata.call("getName", &[])?,
                &event_name,
            ])?,
        ],
    )?;
    Ok(event)
}

/// `dispatchInitializeEvent()`.
fn dispatch_initialize_event(this: &Value, args: &[Value]) -> Outcome {
    let mut event_name = args[0].clone();
    let request_configuration = &args[1];
    let resource = &args[2];
    event_name = match request_configuration.call("getEvent", &[])? {
        value if value.is_truthy() => value,
        _ => event_name.clone(),
    };
    let metadata = request_configuration.call("getMetadata", &[])?;
    let event = construct(
        r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
        &[resource],
    )?;
    this.get("eventDispatcher")?.call(
        "dispatch",
        &[
            &event,
            &php::sprintf(&[
                &Value::from("%s.%s.initialize_%s"),
                &metadata.call("getApplicationName", &[])?,
                &metadata.call("getName", &[])?,
                &event_name,
            ])?,
        ],
    )?;
    Ok(event)
}
