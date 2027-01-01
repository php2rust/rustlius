//! `Positioner`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/Core/Positioner/Positioner.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Core\Positioner\Positioner";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Core\Positioner\PositionerInterface"])
        .import(&[r"Sylius\Component\Core\Model\PositionAwareInterface"])
        .method(
            "updatePosition(\
                 PositionAwareInterface $positionAwareObject, int $newPosition, int \
                 $maxPosition): void",
            update_position,
        )
        .method(
            "hasPositionChanged(\
                 PositionAwareInterface $positionAwareObject, int $newPosition): bool",
            has_position_changed,
        )
        .register();
}

/// `updatePosition()`.
fn update_position(this: &Value, args: &[Value]) -> Outcome {
    let position_aware_object = &args[0];
    let mut new_position = args[1].clone();
    let max_position = &args[2];
    if !this
        .call(
            "hasPositionChanged",
            &[position_aware_object, &new_position],
        )?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    if !ops::less(&new_position, max_position) {
        new_position = Value::from(-1);
    }
    position_aware_object.call("setPosition", &[&new_position])?;
    Ok(Value::Null)
}

/// `hasPositionChanged()`.
fn has_position_changed(_: &Value, args: &[Value]) -> Outcome {
    let position_aware_object = &args[0];
    let new_position = &args[1];
    Ok(Value::from(!same(
        &position_aware_object.call("getPosition", &[])?,
        new_position,
    )))
}
