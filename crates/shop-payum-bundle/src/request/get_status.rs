//! `GetStatus`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/PayumBundle/Request/GetStatus.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\PayumBundle\Request\GetStatus";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\BaseGetStatus")
        .property("protected $status")
        .method("markNew(): void", mark_new)
        .method("isNew(): bool", is_new)
        .method("markSuspended()", mark_suspended)
        .method("isSuspended()", is_suspended)
        .method("markExpired()", mark_expired)
        .method("isExpired()", is_expired)
        .method("markCanceled()", mark_canceled)
        .method("isCanceled()", is_canceled)
        .method("markPending()", mark_pending)
        .method("isPending()", is_pending)
        .method("markFailed()", mark_failed)
        .method("isFailed()", is_failed)
        .method("markUnknown()", mark_unknown)
        .method("isUnknown()", is_unknown)
        .method("markCaptured()", mark_captured)
        .method("isCaptured()", is_captured)
        .method("isAuthorized()", is_authorized)
        .method("markAuthorized()", mark_authorized)
        .method("isRefunded()", is_refunded)
        .method("markRefunded()", mark_refunded)
        .method("isPayedout()", is_payedout)
        .method("markPayedout()", mark_payedout)
        .register();
}

/// `markNew()`.
fn mark_new(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("new"))?;
    Ok(Value::Null)
}

/// `isNew()`.
fn is_new(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(&this.get("status")?, &Value::from("new"))))
}

/// `markSuspended()`.
fn mark_suspended(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("processing"))?;
    Ok(Value::Null)
}

/// `isSuspended()`.
fn is_suspended(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("processing"),
    )))
}

/// `markExpired()`.
fn mark_expired(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("failed"))?;
    Ok(Value::Null)
}

/// `isExpired()`.
fn is_expired(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("failed"),
    )))
}

/// `markCanceled()`.
fn mark_canceled(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("cancelled"))?;
    Ok(Value::Null)
}

/// `isCanceled()`.
fn is_canceled(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("cancelled"),
    )))
}

/// `markPending()`.
fn mark_pending(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("processing"))?;
    Ok(Value::Null)
}

/// `isPending()`.
fn is_pending(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("processing"),
    )))
}

/// `markFailed()`.
fn mark_failed(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("failed"))?;
    Ok(Value::Null)
}

/// `isFailed()`.
fn is_failed(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("failed"),
    )))
}

/// `markUnknown()`.
fn mark_unknown(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("unknown"))?;
    Ok(Value::Null)
}

/// `isUnknown()`.
fn is_unknown(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("unknown"),
    )))
}

/// `markCaptured()`.
fn mark_captured(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("completed"))?;
    Ok(Value::Null)
}

/// `isCaptured()`.
fn is_captured(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("completed"),
    )))
}

/// `isAuthorized()`.
fn is_authorized(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("authorized"),
    )))
}

/// `markAuthorized()`.
fn mark_authorized(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("authorized"))?;
    Ok(Value::Null)
}

/// `isRefunded()`.
fn is_refunded(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("refunded"),
    )))
}

/// `markRefunded()`.
fn mark_refunded(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("refunded"))?;
    Ok(Value::Null)
}

/// `isPayedout()`.
fn is_payedout(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &this.get("status")?,
        &Value::from("refunded"),
    )))
}

/// `markPayedout()`.
fn mark_payedout(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("refunded"))?;
    Ok(Value::Null)
}
