//! `OperationAccessChecker`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Symfony/Security/OperationAccessChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Resource\Symfony\Security\OperationAccessChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Resource\Metadata\OperationAccessCheckerInterface"])
        .import(&[
            r"Sylius\Resource\Context\Context",
            r"Sylius\Resource\Metadata\Operation",
            r"Symfony\Component\ExpressionLanguage\ExpressionLanguage",
            r"Symfony\Component\Security\Core\Authentication\AuthenticationTrustResolverInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
            r"Symfony\Component\Security\Core\Role\RoleHierarchyInterface",
        ])
        .property("private readonly ?ExpressionLanguage $expressionLanguage")
        .property(
            "private readonly ?AuthenticationTrustResolverInterface $authenticationTrustResolver",
        )
        .property("private readonly ?RoleHierarchyInterface $roleHierarchy")
        .property("private readonly ?TokenStorageInterface $tokenStorage")
        .property("private readonly ?AuthorizationCheckerInterface $authorizationChecker")
        .method(
            "__construct(\
                 ?ExpressionLanguage $expressionLanguage = null, \
                 ?AuthenticationTrustResolverInterface $authenticationTrustResolver = null, \
                 ?RoleHierarchyInterface $roleHierarchy = null, ?TokenStorageInterface \
                 $tokenStorage = null, ?AuthorizationCheckerInterface $authorizationChecker = \
                 null)",
            constructor,
        )
        .method(
            "isGranted(Operation $operation, Context $context, array $extraVariables = []): bool",
            is_granted,
        )
        .method(
            "private getVariables(TokenInterface $token): array",
            get_variables,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("expressionLanguage", args[0].clone())?;
    this.set("authenticationTrustResolver", args[1].clone())?;
    this.set("roleHierarchy", args[2].clone())?;
    this.set("tokenStorage", args[3].clone())?;
    this.set("authorizationChecker", args[4].clone())?;
    Ok(Value::Null)
}

/// `isGranted()`.
fn is_granted(this: &Value, args: &[Value]) -> Outcome {
    let operation = &args[0];
    let extra_variables = &args[2];
    if this.get("tokenStorage")?.is_null() || this.get("authenticationTrustResolver")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The \"symfony/security\" library must be installed to use the \"security\" \
                 attribute.",
            )],
        )?);
    }
    if this.get("expressionLanguage")?.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "The \"symfony/expression-language\" library must be installed to use the \
                 \"security\" attribute.",
            )],
        )?);
    }
    let expression = operation.call("getSecurity", &[])?;
    if expression.is_null() {
        return Ok(Value::from(true));
    }
    let mut token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null() {
        token = construct(
            r"Symfony\Component\Security\Core\Authentication\Token\NullToken",
            &[],
        )?;
    }
    let variables = php::array_merge(&[extra_variables, &this.call("getVariables", &[&token])?])?;
    Ok(Value::from(
        this.get("expressionLanguage")?
            .call("evaluate", &[&expression, &variables])?
            .is_truthy(),
    ))
}

/// `getVariables()`.
fn get_variables(this: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    let mut role_names = token.call("getRoleNames", &[])?;
    if !this.get("roleHierarchy")?.is_null() {
        role_names = this
            .get("roleHierarchy")?
            .call("getReachableRoleNames", &[&role_names])?;
    }
    Ok(Value::from(
        php_array!["token" => token.clone(), "user" => token.call("getUser", &[])?, "roles" => role_names.clone(), "trust_resolver" => this.get("authenticationTrustResolver")?, "auth_checker" => this.get("authorizationChecker")?],
    ))
}
