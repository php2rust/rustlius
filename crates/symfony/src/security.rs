//! The tokens and the errors of the sign-in that the code of the shop makes.
//!
//! Upstream: symfony/security-core Authentication/Token/UsernamePasswordToken.php Exception

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::value::PhpArray;
use symfony_security_core::authentication::token::null_token::NULL_TOKEN;
use symfony_security_core::authentication::token::token_interface::{TOKEN_INTERFACE, token_value};
use symfony_security_core::authentication::token::{NullToken, UsernamePasswordToken};
use symfony_security_core::user::user_interface::{USER_INTERFACE, user_of};
use symfony_security_csrf::CsrfToken;
use symfony_security_csrf::values::{self, CSRF_TOKEN};

/// The name of the class.
const TOKEN: &str = r"Symfony\Component\Security\Core\Authentication\Token\UsernamePasswordToken";

/// The interface of the errors of the component.
const ERROR: &str = r"Symfony\Component\Security\Core\Exception\ExceptionInterface";
const RUNTIME: &str = r"Symfony\Component\Security\Core\Exception\RuntimeException";
const AUTHENTICATION: &str = r"Symfony\Component\Security\Core\Exception\AuthenticationException";
const ACCOUNT_STATUS: &str = r"Symfony\Component\Security\Core\Exception\AccountStatusException";
const DISABLED: &str = r"Symfony\Component\Security\Core\Exception\DisabledException";
const CUSTOM_MESSAGE: &str =
    r"Symfony\Component\Security\Core\Exception\CustomUserMessageAccountStatusException";

/// Registers the constructor and the errors.
pub fn declare() {
    php_class::unserialize::register_classes(|classes| {
        symfony_security_core::php::allow_classes(classes);
    });
    register_constructor(TOKEN, token);
    register_constructor(CSRF_TOKEN, csrf_token);
    register_constructor(NULL_TOKEN, |_| Ok(token_value(&NullToken::new_ref())));
    Class::new(RUNTIME)
        .extends("RuntimeException")
        .implements(&[ERROR])
        .register();
    Class::new(AUTHENTICATION)
        .extends(RUNTIME)
        .import(&[TOKEN_INTERFACE])
        .property("private ?TokenInterface $token = null")
        .getter("getToken(): ?TokenInterface", "token")
        .setter("setToken(TokenInterface $token): void", "token")
        .method("getMessageKey(): string", |_, _| {
            Ok("An authentication exception occurred.".into())
        })
        .method("getMessageData(): array", |_, _| Ok(PhpArray::new().into()))
        .register();
    Class::new(ACCOUNT_STATUS)
        .extends(AUTHENTICATION)
        .import(&[USER_INTERFACE])
        .property("private ?UserInterface $user = null")
        .getter("getUser(): ?UserInterface", "user")
        .setter("setUser(UserInterface $user): void", "user")
        .register();
    Class::new(DISABLED)
        .extends(ACCOUNT_STATUS)
        .method("getMessageKey(): string", |_, _| {
            Ok("Account is disabled.".into())
        })
        .register();
    declare_custom_message();
}

fn declare_custom_message() {
    Class::new(CUSTOM_MESSAGE)
        .extends(ACCOUNT_STATUS)
        .property("private string $messageKey")
        .property("private array $messageData = []")
        .method(
            "__construct(string $message = '', array $messageData = [], int $code = 0, ?\\Throwable $previous = null)",
            |this, args| {
                this.set("message", args[0].clone())?;
                this.set("code", args[2].clone())?;
                this.set("previous", args[3].clone())?;
                this.call("setSafeMessage", &[&args[0], &args[1]])
            },
        )
        .method(
            "setSafeMessage(string $messageKey, array $messageData = []): void",
            |this, args| {
                this.set("messageKey", args[0].clone())?;
                this.set("messageData", args[1].clone())?;
                Ok(Value::Null)
            },
        )
        .getter("getMessageKey(): string", "messageKey")
        .getter("getMessageData(): array", "messageData")
        .register();
}

/// `__construct($user, $firewallName, $roles)`.
/// `new CsrfToken($id, $value)`: PHP makes an empty text of `null`.
fn csrf_token(arguments: &[Value]) -> Outcome {
    let text = |index: usize| match arguments.get(index) {
        None | Some(Value::Null) => Ok(String::new()),
        Some(value) => value.text(),
    };
    Ok(values::token_value(CsrfToken::new(
        text(0)?,
        Some(&text(1)?),
    )))
}

fn token(arguments: &[Value]) -> Outcome {
    let none = Value::Null;
    let user = arguments.first().unwrap_or(&none);
    let Some(user) = user_of(user) else {
        let message = format!(
            "{TOKEN}::__construct(): Argument #1 ($user) must be of type {USER_INTERFACE}, {} given",
            user.debug_type()
        );
        return Err(Thrown::new("TypeError", message, 0));
    };
    let firewall = arguments.get(1).map(Value::text).transpose()?;
    let roles = arguments.get(2).map(php::values).transpose()?;
    let roles: Result<Vec<String>, Thrown> = roles.iter().flatten().map(Value::text).collect();
    let token = UsernamePasswordToken::new(user, &firewall.unwrap_or_default(), roles?);
    let token = token.map_err(|error| error.to_thrown())?;
    Ok(token_value(&token.into_ref()))
}
