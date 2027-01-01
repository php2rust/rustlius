//! `CircularDependencyBreakingErrorListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/CircularDependencyBreakingErrorListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\EventListener\CircularDependencyBreakingErrorListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Component\HttpKernel\EventListener\ErrorListener",
            r"Symfony\Component\HttpKernel\Event\ControllerArgumentsEvent",
            r"Symfony\Component\HttpKernel\Event\ExceptionEvent",
            r"Symfony\Component\HttpKernel\Event\ResponseEvent",
            "Throwable",
        ])
        .property("private ErrorListener $decoratedListener")
        .method("__construct(ErrorListener $decoratedListener)", constructor)
        .method(
            "logKernelException(ExceptionEvent $event): void",
            log_kernel_exception,
        )
        .method(
            "onKernelException(ExceptionEvent $event): void",
            on_kernel_exception,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onControllerArguments(ControllerArgumentsEvent $event): void",
            on_controller_arguments,
        )
        .method(
            "removeCspHeader(ResponseEvent $event): void",
            remove_csp_header,
        )
        .method(
            "private breakCircularDependency(Throwable $throwable): void",
            break_circular_dependency,
        )
        .method(
            "private removePreviousFromThrowable(Throwable $throwable): void",
            remove_previous_from_throwable,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decoratedListener", args[0].clone())?;
    Ok(Value::Null)
}

/// `logKernelException()`.
fn log_kernel_exception(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("decoratedListener")?
        .call("logKernelException", &[event])?;
    Ok(Value::Null)
}

/// `onKernelException()`.
fn on_kernel_exception(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    match php::attempt(|| {
        this.get("decoratedListener")?
            .call("onKernelException", &[event])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Throwable"]) => {
            let throwable = php::caught(thrown);
            this.call("breakCircularDependency", &[&throwable])?;
            return Err(php::to_thrown(&throwable));
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["kernel.controller_arguments" => "onControllerArguments", "kernel.exception" => Value::from(php_array![Value::from(php_array!["logKernelException", 0]), Value::from(php_array!["onKernelException", -128])]), "kernel.response" => Value::from(php_array!["removeCspHeader", -128])],
    ))
}

/// `onControllerArguments()`.
fn on_controller_arguments(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("decoratedListener")?
        .call("onControllerArguments", &[event])?;
    Ok(Value::Null)
}

/// `removeCspHeader()`.
fn remove_csp_header(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.get("decoratedListener")?
        .call("removeCspHeader", &[event])?;
    Ok(Value::Null)
}

/// `breakCircularDependency()`.
fn break_circular_dependency(this: &Value, args: &[Value]) -> Outcome {
    let mut throwable = args[0].clone();
    let mut throwables = Value::from(PhpArray::new());
    loop {
        php::assign(&mut throwables, &[None], throwable.clone())?;
        if php::in_array(&[
            &throwable.call("getPrevious", &[])?,
            &throwables,
            &Value::from(true),
        ])?
        .is_truthy()
        {
            this.call("removePreviousFromThrowable", &[&throwable])?;
        }
        throwable = throwable.call("getPrevious", &[])?;

        if !(!throwable.is_null()) {
            break;
        }
    }
    Ok(Value::Null)
}

/// `removePreviousFromThrowable()`.
fn remove_previous_from_throwable(_: &Value, args: &[Value]) -> Outcome {
    let throwable = &args[0];
    let previous = construct(
        "ReflectionProperty",
        &[
            &if throwable.is_a("Exception") {
                "Exception".into()
            } else {
                "Error".into()
            },
            &Value::from("previous"),
        ],
    )?;
    previous.call("setValue", &[throwable, &Value::Null])?;
    Ok(Value::Null)
}
