//! `ComponentToolsTrait`.
//!
//! Upstream: symfony/ux-live-component/src/ComponentToolsTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn component_tools(class: Class) -> Class {
    class
        .property(r"private \Symfony\UX\LiveComponent\LiveResponder $liveResponder")
        .setter(
            r"setLiveResponder(\Symfony\UX\LiveComponent\LiveResponder $liveResponder): void",
            "liveResponder",
        )
        .method(
            "emit(string $eventName, array $data = [], ?string $componentName = null): void",
            emit,
        )
        .method(
            "emitUp(string $eventName, array $data = [], ?string $componentName = null): void",
            emit_up,
        )
        .method(
            "emitSelf(string $eventName, array $data = []): void",
            emit_self,
        )
        .method(
            "dispatchBrowserEvent(string $eventName, array $payload = []): void",
            dispatch_browser_event,
        )
}

/// `emit()`.
fn emit(this: &Value, args: &[Value]) -> Outcome {
    let event_name = &args[0];
    let data = &args[1];
    let component_name = &args[2];
    this.get("liveResponder")?
        .call("emit", &[event_name, data, component_name])?;
    Ok(Value::Null)
}

/// `emitUp()`.
fn emit_up(this: &Value, args: &[Value]) -> Outcome {
    let event_name = &args[0];
    let data = &args[1];
    let component_name = &args[2];
    this.get("liveResponder")?
        .call("emitUp", &[event_name, data, component_name])?;
    Ok(Value::Null)
}

/// `emitSelf()`.
fn emit_self(this: &Value, args: &[Value]) -> Outcome {
    let event_name = &args[0];
    let data = &args[1];
    this.get("liveResponder")?
        .call("emitSelf", &[event_name, data])?;
    Ok(Value::Null)
}

/// `dispatchBrowserEvent()`.
fn dispatch_browser_event(this: &Value, args: &[Value]) -> Outcome {
    let event_name = &args[0];
    let payload = &args[1];
    this.get("liveResponder")?
        .call("dispatchBrowserEvent", &[event_name, payload])?;
    Ok(Value::Null)
}
