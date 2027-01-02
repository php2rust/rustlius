//! `StorageExtension`.
//!
//! Upstream: payum/core/Payum/Core/Extension/StorageExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Extension\StorageExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Payum\Core\Extension\ExtensionInterface"])
        .import(&[r"Payum\Core\Storage\StorageInterface"])
        .property("protected $storage")
        .property("protected $scheduledForUpdateModels = []")
        .setter("__construct(StorageInterface $storage)", "storage")
        .method("onPreExecute(Context $context)", on_pre_execute)
        .method("onExecute(Context $context)", on_execute)
        .method("onPostExecute(Context $context)", on_post_execute)
        .method(
            "protected scheduleForUpdateIfSupported($model)",
            schedule_for_update_if_supported,
        )
        .register();
}

/// `onPreExecute()`.
fn on_pre_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let request = context.call("getRequest", &[])?;
    if loose(
        &Value::from(false),
        &Value::from(request.is_a(r"Payum\Core\Model\ModelAggregateInterface")),
    ) {
        return Ok(Value::Null);
    }
    if request
        .call("getModel", &[])?
        .is_a(r"Payum\Core\Storage\IdentityInterface")
    {
        let identity = request.call("getModel", &[])?;
        let model = this.get("storage")?.call("find", &[&identity])?;
        if loose(&Value::from(false), &model) {
            return Ok(Value::Null);
        }
        request.call("setModel", &[&model])?;
    }
    this.call(
        "scheduleForUpdateIfSupported",
        &[&request.call("getModel", &[])?],
    )?;
    Ok(Value::Null)
}

/// `onExecute()`.
fn on_execute(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `onPostExecute()`.
fn on_post_execute(this: &Value, args: &[Value]) -> Outcome {
    let context = &args[0];
    let request = context.call("getRequest", &[])?;
    if request.is_a(r"Payum\Core\Model\ModelAggregateInterface") {
        this.call(
            "scheduleForUpdateIfSupported",
            &[&request.call("getModel", &[])?],
        )?;
    }
    if loose(&Value::from(false), &context.call("getPrevious", &[])?) {
        for (model_hash, model) in this.get("scheduledForUpdateModels")?.pairs()? {
            this.get("storage")?.call("update", &[&model])?;
            this.unset_item("scheduledForUpdateModels", &model_hash)?;
        }
    }
    Ok(Value::Null)
}

/// `scheduleForUpdateIfSupported()`.
fn schedule_for_update_if_supported(this: &Value, args: &[Value]) -> Outcome {
    let model = &args[0];
    if this.get("storage")?.call("support", &[model])?.is_truthy() {
        let model_hash = php::spl_object_hash(&[model])?;
        if php::array_key_exists(&[&model_hash, &this.get("scheduledForUpdateModels")?])?
            .is_truthy()
        {
            return Ok(Value::Null);
        }
        this.assign_item(
            "scheduledForUpdateModels",
            &[Some(model_hash.clone())],
            model.clone(),
        )?;
    }
    Ok(Value::Null)
}
