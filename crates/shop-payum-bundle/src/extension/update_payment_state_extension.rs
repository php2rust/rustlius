//! `UpdatePaymentStateExtension`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Extension/UpdatePaymentStateExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Extension\UpdatePaymentStateExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .import(&[
            r"Payum\Core\Extension\Context",
            r"Sylius\Abstraction\StateMachine\StateMachineInterface",
            r"Sylius\Component\Payment\Model\PaymentInterface",
        ])
        .property("private StateMachineInterface $factory")
        .method("__construct(StateMachineInterface $factory)", constructor)
        .method("onPreExecute(Context $context): void", on_pre_execute)
        .method("onExecute(Context $context): void", on_execute)
        .method("onPostExecute(Context $context): void", on_post_execute)
        .method(
            "private updatePaymentState(PaymentInterface $payment, string $nextState): void",
            update_payment_state,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("factory", args[0].clone())?;
    Ok(Value::Null)
}

/// `onPreExecute()`.
fn on_pre_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let status;
    let previous_stack = context.call("getPrevious", &[])?;
    let previous_stack_size = php::count(&[&previous_stack])?;
    if ops::less(&Value::from(1), &previous_stack_size) {
        return Ok(Value::Null);
    }
    if same(&previous_stack_size, &Value::from(1)) {
        let previous_action_class_name = php::class_of(
            &previous_stack
                .item(&Value::from(0))?
                .call("getAction", &[])?,
        );
        if same(
            &Value::from(false),
            &php::stripos(&[
                &previous_action_class_name,
                &Value::from("NotifyNullAction"),
            ])?,
        ) {
            return Ok(Value::Null);
        }
    }
    let request = context.call("getRequest", &[])?;
    if !request.is_a(r"Payum\Core\Request\Generic") {
        return Ok(Value::Null);
    }
    if !request.is_a(r"Payum\Core\Request\GetStatusInterface")
        && !request.is_a(r"Payum\Core\Request\Notify")
    {
        return Ok(Value::Null);
    }
    let payment = request.call("getFirstModel", &[])?;
    if !payment.is_a(r"Sylius\Component\Payment\Model\PaymentInterface") {
        return Ok(Value::Null);
    }
    if !context.call("getException", &[])?.is_null() {
        return Ok(Value::Null);
    }
    context.call("getGateway", &[])?.call(
        "execute",
        &[&{
            status = construct(r"Sylius\Bundle\PayumBundle\Request\GetStatus", &[&payment])?;
            status.clone()
        }],
    )?;
    let value = status.call("getValue", &[])?;
    if !same(&payment.call("getState", &[])?, &value) && !same(&Value::from("unknown"), &value) {
        this.call("updatePaymentState", &[&payment, &value])?;
    }
    Ok(Value::Null)
}

/// `updatePaymentState()`.
fn update_payment_state(this: &Value, args: &[Value]) -> Outcome {
    let payment = &args[0];
    let next_state = &args[1];
    let transition = this.get("factory")?.call(
        "getTransitionToState",
        &[payment, &Value::from("sylius_payment"), next_state],
    )?;
    if !transition.is_null() {
        this.get("factory")?.call(
            "apply",
            &[payment, &Value::from("sylius_payment"), &transition],
        )?;
    }
    Ok(Value::Null)
}
