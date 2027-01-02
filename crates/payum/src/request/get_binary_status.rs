//! `GetBinaryStatus`.
//!
//! Upstream: payum/core/Payum/Core/Request/GetBinaryStatus.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Request\GetBinaryStatus";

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
    this.set("status", Value::from(4))?;
    Ok(Value::Null)
}

/// `isCaptured()`.
fn is_captured(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(4)])
}

/// `markAuthorized()`.
fn mark_authorized(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(8))?;
    Ok(Value::Null)
}

/// `isAuthorized()`.
fn is_authorized(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(8)])
}

/// `markPayedout()`.
fn mark_payedout(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(4_194_304))?;
    Ok(Value::Null)
}

/// `isPayedout()`.
fn is_payedout(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(4_194_304)])
}

/// `markRefunded()`.
fn mark_refunded(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(16))?;
    Ok(Value::Null)
}

/// `isRefunded()`.
fn is_refunded(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(16)])
}

/// `markSuspended()`.
fn mark_suspended(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(524_288))?;
    Ok(Value::Null)
}

/// `isSuspended()`.
fn is_suspended(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(524_288)])
}

/// `markExpired()`.
fn mark_expired(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(262_144))?;
    Ok(Value::Null)
}

/// `isExpired()`.
fn is_expired(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(262_144)])
}

/// `markCanceled()`.
fn mark_canceled(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(32))?;
    Ok(Value::Null)
}

/// `isCanceled()`.
fn is_canceled(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(32)])
}

/// `markPending()`.
fn mark_pending(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(1024))?;
    Ok(Value::Null)
}

/// `isPending()`.
fn is_pending(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(1024)])
}

/// `markFailed()`.
fn mark_failed(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(1_048_576))?;
    Ok(Value::Null)
}

/// `isFailed()`.
fn is_failed(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(1_048_576)])
}

/// `markNew()`.
fn mark_new(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(2))?;
    Ok(Value::Null)
}

/// `isNew()`.
fn is_new(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(2)])
}

/// `markUnknown()`.
fn mark_unknown(this: &Value, _: &[Value]) -> Outcome {
    this.set("status", Value::from(2_097_152))?;
    Ok(Value::Null)
}

/// `isUnknown()`.
fn is_unknown(this: &Value, _: &[Value]) -> Outcome {
    this.call("isCurrentStatusEqualTo", &[&Value::from(2_097_152)])
}

/// `isCurrentStatusEqualTo()`.
fn is_current_status_equal_to(this: &Value, args: &[Value]) -> Outcome {
    let expected_status = &args[0];
    let expected = expected_status.int();
    Ok(((expected | this.call("getValue", &[])?.int()) == expected).into())
}
