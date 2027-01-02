//! `Mask`.
//!
//! Upstream: payum/core/Payum/Core/Security/Util/Mask.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Payum\Core\Security\Util\Mask";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .method(
            "static mask($value, $maskSymbol = null, $showLast = 3)",
            mask,
        )
        .register();
}

/// `mask()`.
fn mask(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    let mut mask_symbol = args[1].clone();
    let mut show_last = args[2].clone();
    let mut show_reg_exp_part = Value::Null;
    mask_symbol = match mask_symbol.clone() {
        value if value.is_truthy() => value,
        _ => "X".into(),
    };
    show_last = php::max(&[&Value::from(0), &show_last])?;
    if !ops::less(
        &ops::mul(&ops::add(&show_last, &Value::from(1))?, &Value::from(2))?,
        &php::mb_strlen(&[value])?,
    ) || loose(&Value::from(false), &show_last)
    {
        show_reg_exp_part = "".into();
    } else {
        show_reg_exp_part =
            php::concat(&[&Value::from("(?!(.){0,"), &show_last, &Value::from("}$)")])?;
    }
    php::preg_replace(&[
        &php::concat(&[
            &Value::from(r"/(?!^.?)[^-_\s]"),
            &show_reg_exp_part,
            &Value::from("/u"),
        ])?,
        &mask_symbol,
        value,
    ])
}
