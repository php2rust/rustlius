//! `GetHumanStatus`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetHumanStatus.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetHumanStatus";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Payum\Core\Request\BaseGetStatus")
        .method("markCaptured()", mark_captured)
        .method("isCaptured()", is_captured)
        .method("markAuthorized()", mark_authorized)
        .method("isAuthorized()", is_authorized)
        .method("markPayedout()", mark_payedout)
        .method("isPayedout()", is_payedout)
        .method("markRefunded()", mark_refunded)
        .method("isRefunded()", is_refunded)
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
        .method("markNew()", mark_new)
        .method("isNew()", is_new)
        .method("markUnknown()", mark_unknown)
        .method("isUnknown()", is_unknown)
        .method(
            "protected isCurrentStatusEqualTo($expectedStatus)",
            is_current_status_equal_to,
        )
        .register();
}

/// `markCaptured()`.
fn mark_captured(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("captured"))?;
    Ok(Value::Null)
}

/// `isCaptured()`.
fn is_captured(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("captured")])
}

/// `markAuthorized()`.
fn mark_authorized(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("authorized"))?;
    Ok(Value::Null)
}

/// `isAuthorized()`.
fn is_authorized(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("authorized")])
}

/// `markPayedout()`.
fn mark_payedout(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("payedout"))?;
    Ok(Value::Null)
}

/// `isPayedout()`.
fn is_payedout(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("payedout")])
}

/// `markRefunded()`.
fn mark_refunded(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("refunded"))?;
    Ok(Value::Null)
}

/// `isRefunded()`.
fn is_refunded(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("refunded")])
}

/// `markSuspended()`.
fn mark_suspended(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("suspended"))?;
    Ok(Value::Null)
}

/// `isSuspended()`.
fn is_suspended(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("suspended")])
}

/// `markExpired()`.
fn mark_expired(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("expired"))?;
    Ok(Value::Null)
}

/// `isExpired()`.
fn is_expired(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("expired")])
}

/// `markCanceled()`.
fn mark_canceled(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("canceled"))?;
    Ok(Value::Null)
}

/// `isCanceled()`.
fn is_canceled(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("canceled")])
}

/// `markPending()`.
fn mark_pending(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("pending"))?;
    Ok(Value::Null)
}

/// `isPending()`.
fn is_pending(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("pending")])
}

/// `markFailed()`.
fn mark_failed(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("failed"))?;
    Ok(Value::Null)
}

/// `isFailed()`.
fn is_failed(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("failed")])
}

/// `markNew()`.
fn mark_new(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("new"))?;
    Ok(Value::Null)
}

/// `isNew()`.
fn is_new(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("new")])
}

/// `markUnknown()`.
fn mark_unknown(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from("unknown"))?;
    Ok(Value::Null)
}

/// `isUnknown()`.
fn is_unknown(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from("unknown")])
}

/// `isCurrentStatusEqualTo()`.
fn is_current_status_equal_to(this: &Value, args: &[Value]) -> Outcome {
    let expected_status = &args[0];
    Ok(Value::from(same(
        &this.call("getValue", &[])?,
        expected_status,
    )))
}
