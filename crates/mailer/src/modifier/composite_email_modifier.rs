//! `CompositeEmailModifier`.
//!
//! Upstream: sylius/mailer-bundle/src/Component/Modifier/CompositeEmailModifier.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Mailer\Modifier\CompositeEmailModifier";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Mailer\Modifier\EmailModifierInterface"])
        .import(&[r"Sylius\Component\Mailer\Model\EmailInterface"])
        .property("private iterable $emailModifiers")
        .method("__construct(iterable $emailModifiers = [])", constructor)
        .method(
            "modify(EmailInterface $email, array $factors = []): EmailInterface",
            modify,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("emailModifiers", args[0].clone())?;
    Ok(Value::Null)
}

/// `modify()`.
fn modify(this: &Value, args: &[Value]) -> Outcome {
    let mut email = args[0].clone();
    let factors = &args[1];
    for (_, modifier) in this.get("emailModifiers")?.pairs()? {
        email = modifier.call("modify", &[&email, factors])?;
    }
    Ok(email)
}
