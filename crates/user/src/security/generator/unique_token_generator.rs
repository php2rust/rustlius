//! `UniqueTokenGenerator`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/Generator/UniqueTokenGenerator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Security\Generator\UniqueTokenGenerator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\User\Security\Generator\GeneratorInterface"])
        .import(&[
            r"Sylius\Component\User\Security\Checker\UniquenessCheckerInterface",
            r"Sylius\Resource\Generator\RandomnessGeneratorInterface",
        ])
        .property("private int $tokenLength")
        .property("private RandomnessGeneratorInterface $generator")
        .property("private UniquenessCheckerInterface $uniquenessChecker")
        .method(
            "__construct(\
                 RandomnessGeneratorInterface $generator, UniquenessCheckerInterface \
                 $uniquenessChecker, int $tokenLength)",
            constructor,
        )
        .method("generate(): string", generate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("generator", args[0].clone())?;
    this.set("uniquenessChecker", args[1].clone())?;
    let token_length = &args[2];
    assert::greater_than_eq(&[
        token_length,
        &Value::from(1),
        &Value::from("The value of token length has to be at least 1."),
    ])?;
    this.set("tokenLength", token_length.clone())?;
    Ok(Value::Null)
}

/// `generate()`.
fn generate(this: &Value, _: &[Value]) -> Outcome {
    let mut token;
    loop {
        token = this
            .get("generator")?
            .call("generateUriSafeString", &[&this.get("tokenLength")?])?;

        if !(!this
            .get("uniquenessChecker")?
            .call("isUnique", &[&token])?
            .is_truthy())
        {
            break;
        }
    }
    Ok(token)
}
