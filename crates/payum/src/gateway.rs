//! `Gateway`.
//!
//! Upstream: payum/core/Payum/Core/Gateway.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Gateway";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\GatewayInterface"])
        .import(&[
            r"Payum\Core\Action\ActionInterface",
            r"Payum\Core\Extension\Context",
            r"Payum\Core\Extension\ExtensionInterface",
        ])
        .property("protected $actions")
        .property("protected $apis")
        .property("protected $extensions")
        .property("protected $stack")
        .method("__construct()", constructor)
        .method("addApi($api, $forcePrepend = false)", add_api)
        .method(
            "addAction(ActionInterface $action, $forcePrepend = false)",
            add_action,
        )
        .method(
            "addExtension(ExtensionInterface $extension, $forcePrepend = false)",
            add_extension,
        )
        .method("execute($request, $catchReply = false)", execute)
        .method(
            "protected onPostExecuteWithException(Context $context)",
            on_post_execute_with_exception,
        )
        .method(
            "protected findActionSupported($request)",
            find_action_supported,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, _: &[Value]) -> Outcome {
    this.set("stack", Value::from(PhpArray::new()))?;
    this.set("actions", Value::from(PhpArray::new()))?;
    this.set("apis", Value::from(PhpArray::new()))?;
    this.set(
        "extensions",
        construct(r"Payum\Core\Extension\ExtensionCollection", &[])?,
    )?;
    Ok(Value::Null)
}

/// `addApi()`.
fn add_api(this: &Value, args: &[Value]) -> Outcome {
    let api = &args[0];
    let force_prepend = &args[1];
    if force_prepend.is_truthy() {
        {
            let mut list = this.get("apis")?;
            let result = php::array_unshift(&mut list, &[api])?;
            this.set("apis", list)?;
            result
        };
    } else {
        {
            let mut list = this.get("apis")?;
            let result = php::array_push(&mut list, &[api])?;
            this.set("apis", list)?;
            result
        };
    }
    Ok(Value::Null)
}

/// `addAction()`.
fn add_action(this: &Value, args: &[Value]) -> Outcome {
    let action = &args[0];
    let force_prepend = &args[1];
    if force_prepend.is_truthy() {
        {
            let mut list = this.get("actions")?;
            let result = php::array_unshift(&mut list, &[action])?;
            this.set("actions", list)?;
            result
        };
    } else {
        {
            let mut list = this.get("actions")?;
            let result = php::array_push(&mut list, &[action])?;
            this.set("actions", list)?;
            result
        };
    }
    Ok(Value::Null)
}

/// `addExtension()`.
fn add_extension(this: &Value, args: &[Value]) -> Outcome {
    let extension = &args[0];
    let force_prepend = &args[1];
    this.get("extensions")?
        .call("addExtension", &[extension, force_prepend])?;
    Ok(Value::Null)
}

/// `execute()`.
fn execute(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let catch_reply = &args[1];
    let context = construct(
        r"Payum\Core\Extension\Context",
        &[this, request, &this.get("stack")?],
    )?;
    {
        let mut list = this.get("stack")?;
        let result = php::array_push(&mut list, &[&context])?;
        this.set("stack", list)?;
        result
    };
    match php::attempt(|| {
        this.get("extensions")?.call("onPreExecute", &[&context])?;
        if loose(&Value::from(false), &context.call("getAction", &[])?) {
            let action = this.call("findActionSupported", &[&context.call("getRequest", &[])?])?;
            if loose(&Value::from(false), &action) {
                return Err(php::to_thrown(&call_static(
                    r"Payum\Core\Exception\RequestNotSupportedException",
                    "create",
                    &[&context.call("getRequest", &[])?],
                )?));
            }
            context.call("setAction", &[&action])?;
        }
        this.get("extensions")?.call("onExecute", &[&context])?;
        context
            .call("getAction", &[])?
            .call("execute", &[request])?;
        this.get("extensions")?.call("onPostExecute", &[&context])?;
        {
            let mut list = this.get("stack")?;
            let result = php::array_pop(&mut list, &[])?;
            this.set("stack", list)?;
            result
        };
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &[r"Payum\Core\Reply\ReplyInterface"]) => {
            let reply = php::caught(thrown);
            context.call("setReply", &[&reply])?;
            this.get("extensions")?.call("onPostExecute", &[&context])?;
            {
                let mut list = this.get("stack")?;
                let result = php::array_pop(&mut list, &[])?;
                this.set("stack", list)?;
                result
            };
            if catch_reply.is_truthy() && context.call("getReply", &[])?.is_truthy() {
                return context.call("getReply", &[]);
            }
            if context.call("getReply", &[])?.is_truthy() {
                return Err(php::to_thrown(&context.call("getReply", &[])?));
            }
        }
        Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {
            let e = php::caught(thrown);
            context.call("setException", &[&e])?;
            this.call("onPostExecuteWithException", &[&context])?;
        }
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}

/// `onPostExecuteWithException()`.
fn on_post_execute_with_exception(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let mut prev = Value::Null;
    {
        let mut list = this.get("stack")?;
        let result = php::array_pop(&mut list, &[])?;
        this.set("stack", list)?;
        result
    };
    let exception = context.call("getException", &[])?;
    match php::attempt(|| {
        this.get("extensions")?.call("onPostExecute", &[context])?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown) if php::is_thrown(&thrown, &["Exception"]) => {
            let e = php::caught(thrown);
            let mut wrapper = e.clone();
            while ({
                prev = wrapper.call("getPrevious", &[])?;
                prev.clone()
            })
            .is_truthy()
            {
                wrapper = prev.clone();
                if same(&exception, &wrapper) {
                    return Err(php::to_thrown(&e));
                }
            }
            prev = construct(
                "ReflectionProperty",
                &[&Value::from("Exception"), &Value::from("previous")],
            )?;
            prev.call("setAccessible", &[&Value::from(true)])?;
            prev.call("setValue", &[&wrapper, &exception])?;
            return Err(php::to_thrown(&e));
        }
        Err(thrown) => return Err(thrown),
    }
    if context.call("getException", &[])?.is_truthy() {
        return Err(php::to_thrown(&context.call("getException", &[])?));
    }
    Ok(Value::Null)
}

/// `findActionSupported()`.
fn find_action_supported(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    for (_, action) in this.get("actions")?.pairs()? {
        if action.is_a(r"Payum\Core\GatewayAwareInterface") {
            action.call("setGateway", &[this])?;
        }
        if action.is_a(r"Payum\Core\ApiAwareInterface") {
            let mut api_set = Value::from(false);
            let mut unsupported_exception = Value::Null;
            for (_, api) in this.get("apis")?.pairs()? {
                match action.call("setApi", &[&api]) {
                    Ok(_) => {
                        api_set = Value::from(true);
                        break;
                    }
                    Err(thrown)
                        if php::is_thrown(
                            &thrown,
                            &[r"Payum\Core\Exception\UnsupportedApiException"],
                        ) =>
                    {
                        let e = php::caught(thrown);
                        unsupported_exception = e.clone();
                    }
                    Err(thrown) => return Err(thrown),
                }
            }
            if loose(&Value::from(false), &api_set) {
                return Err(php::exception(
                    r"Payum\Core\Exception\LogicException",
                    &[
                        &php::sprintf(&[
                            &Value::from("Cannot find right api for the action %s"),
                            &php::get_class(&[&action])?,
                        ])?,
                        &Value::from(0),
                        &unsupported_exception,
                    ],
                )?);
            }
        }
        if action.call("supports", &[request])?.is_truthy() {
            return Ok(action);
        }
    }
    Ok(Value::from(false))
}
