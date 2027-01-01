//! `UserRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Doctrine/ORM/UserRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Doctrine\ORM\UserRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\User\Repository\UserRepositoryInterface"])
        .import(&[r"Sylius\Component\User\Model\UserInterface"])
        .method(
            "findOneByEmail(string $email): ?UserInterface",
            find_one_by_email,
        )
        .register();
}

/// `findOneByEmail()`.
fn find_one_by_email(this: &Value, args: &[Value]) -> Outcome {
    let email = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.emailCanonical = :email")])?
        .call("setParameter", &[&Value::from("email"), email])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}
