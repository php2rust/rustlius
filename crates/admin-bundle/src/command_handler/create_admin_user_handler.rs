//! `CreateAdminUserHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/CommandHandler/CreateAdminUserHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\CommandHandler\CreateAdminUserHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\AdminBundle\Command\CreateAdminUser",
            r"Sylius\Component\Core\Model\AdminUserInterface",
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Resource\Factory\FactoryInterface",
            r"Symfony\Component\Validator\ConstraintViolationListInterface",
            r"Symfony\Component\Validator\Validator\ValidatorInterface",
        ])
        .property("private UserRepositoryInterface $adminUserRepository")
        .property("private FactoryInterface $adminUserFactory")
        .property("private CanonicalizerInterface $canonicalizer")
        .property("private ValidatorInterface $validator")
        .property("private array $validationGroups")
        .method(
            "__construct(\
                 UserRepositoryInterface $adminUserRepository, FactoryInterface \
                 $adminUserFactory, CanonicalizerInterface $canonicalizer, ValidatorInterface \
                 $validator, array $validationGroups)",
            constructor,
        )
        .method("__invoke(CreateAdminUser $command): void", invoke)
        .method(
            "private setUpAdminUser(CreateAdminUser $command): AdminUserInterface",
            set_up_admin_user,
        )
        .method(
            "private getViolationMessages(\
                 ConstraintViolationListInterface $constraintViolationList): iterable",
            get_violation_messages,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adminUserRepository", args[0].clone())?;
    this.set("adminUserFactory", args[1].clone())?;
    this.set("canonicalizer", args[2].clone())?;
    this.set("validator", args[3].clone())?;
    this.set("validationGroups", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let admin_user = this.call("setUpAdminUser", &[command])?;
    let constraint_violation_list = this.get("validator")?.call(
        "validate",
        &[&admin_user, &Value::Null, &this.get("validationGroups")?],
    )?;
    if constraint_violation_list.call("count", &[])?.is_truthy() {
        let violation_messages =
            this.call("getViolationMessages", &[&constraint_violation_list])?;
        return Err(php::exception(
            r"Sylius\Bundle\AdminBundle\Exception\CreateAdminUserFailedException",
            &[&php::implode(&[
                &Value::from("\n"),
                &php::array_merge(&[&php::unpacked(&violation_messages)?])?,
            ])?],
        )?);
    }
    this.get("adminUserRepository")?
        .call("add", &[&admin_user])?;
    Ok(Value::Null)
}

/// `setUpAdminUser()`.
fn set_up_admin_user(this: &Value, args: &[Value]) -> Outcome {
    let command = &args[0];
    let admin_user = this.get("adminUserFactory")?.call("createNew", &[])?;
    admin_user.call(
        "setEmail",
        &[&this
            .get("canonicalizer")?
            .call("canonicalize", &[&command.call("getEmail", &[])?])?],
    )?;
    admin_user.call("setUsername", &[&command.call("getUsername", &[])?])?;
    admin_user.call(
        "setPlainPassword",
        &[&command.call("getPlainPassword", &[])?],
    )?;
    admin_user.call("setFirstName", &[&command.call("getFirstName", &[])?])?;
    admin_user.call("setLastName", &[&command.call("getLastName", &[])?])?;
    admin_user.call("setLocaleCode", &[&command.call("getLocaleCode", &[])?])?;
    admin_user.call("setEnabled", &[&command.call("isEnabled", &[])?])?;
    if command.call("hasAdministrationAccess", &[])?.is_truthy() {
        admin_user.call("addRole", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])?;
    } else {
        admin_user.call("removeRole", &[&Value::from("ROLE_ADMINISTRATION_ACCESS")])?;
    }
    if command.call("hasApiAccess", &[])?.is_truthy() {
        admin_user.call("addRole", &[&Value::from("ROLE_API_ACCESS")])?;
    } else {
        admin_user.call("removeRole", &[&Value::from("ROLE_API_ACCESS")])?;
    }
    Ok(admin_user)
}

/// `getViolationMessages()`.
fn get_violation_messages(_: &Value, args: &[Value]) -> Outcome {
    let constraint_violation_list = &args[0];
    let mut messages = Vec::new();
    for (_, violation) in constraint_violation_list.pairs()? {
        messages.push(violation.call("getMessage", &[])?);
    }
    Ok(PhpArray::list(messages).into())
}
