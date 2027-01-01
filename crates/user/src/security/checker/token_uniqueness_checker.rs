//! `TokenUniquenessChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/Checker/TokenUniquenessChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Security\Checker\TokenUniquenessChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\User\Security\Checker\UniquenessCheckerInterface"])
        .import(&[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"])
        .property("private RepositoryInterface $repository")
        .property("private string $tokenFieldName")
        .method(
            "__construct(RepositoryInterface $repository, string $tokenFieldName)",
            constructor,
        )
        .method("isUnique(string $token): bool", is_unique)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("repository", args[0].clone())?;
    this.set("tokenFieldName", args[1].clone())?;
    Ok(Value::Null)
}

/// `isUnique()`.
fn is_unique(this: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    Ok(Value::from(
        this.get("repository")?
            .call(
                "findOneBy",
                &[&Value::from(
                    php_array![php::key(&this.get("tokenFieldName")?)? => token.clone()],
                )],
            )?
            .is_null(),
    ))
}
