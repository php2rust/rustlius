//! The service of each template and component in a hook.
//!
//! Upstream: sylius/twig-hooks
//! src/DependencyInjection/SyliusTwigHooksExtension.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::{Error, Result};
use symfony_expression_language::{ExpressionLanguage, IGNORE_UNKNOWN_VARIABLES};

/// The class of a template in a hook.
pub const TEMPLATE: &str = "Sylius\\TwigHooks\\Hookable\\HookableTemplate";
/// The class of a component in a hook.
pub const COMPONENT: &str = "Sylius\\TwigHooks\\Hookable\\HookableComponent";
/// The class of a template or component that is off.
pub const DISABLED: &str = "Sylius\\TwigHooks\\Hookable\\DisabledHookable";

/// `registerHooks()`.
pub fn register(config: &PhpArray, container: &mut ContainerBuilder) -> Result<()> {
    let types = config::array(config, "supported_hookable_types");
    let expressions = expression_language()?;
    for (hook, hookables) in &config::array(config, "hooks") {
        let hook = config::key(hook);
        for (name, hookable) in hookables.as_array().into_iter().flatten() {
            let name = config::key(name);
            let hookable = hookable.as_array().cloned().unwrap_or_default();
            let type_ = config::string(config::get(&hookable, "type"));
            let Some(class) = config::opt_string(&types, &type_) else {
                return Err(Error::invalid_argument(format!(
                    "Hookable type \"{type_}\" is not supported."
                )));
            };
            if let Some(condition) = config::opt_string(&hookable, "condition") {
                lint(&expressions, &condition).map_err(|error| {
                    Error::invalid_argument(format!(
                        "Failed to lint the \"{condition}\" condition of the \"{name}\" hookable in the \"{hook}\" hook. Error: {error}\"."
                    ))
                })?;
            }
            add(container, &class, (&hook, &name), &hookable)?;
        }
    }
    Ok(())
}

/// The language of the conditions, with `is_granted()`.
fn expression_language() -> Result<ExpressionLanguage> {
    let mut language = ExpressionLanguage::new();
    language
        .register(
            "is_granted",
            |arguments| {
                let arguments: Vec<_> = arguments.iter().map(ToString::to_string).collect();
                Ok(format!("is_granted({})", arguments.join(", ")).into())
            },
            |_, _| Ok(Value::Bool(false)),
        )
        .map_err(|error| Error::runtime(error.to_string()))?;
    Ok(language)
}

/// The condition without its `@=` must be an expression.
fn lint(
    language: &ExpressionLanguage,
    condition: &str,
) -> std::result::Result<(), symfony_expression_language::Error> {
    let expression = condition.get(2..).unwrap_or_default();
    language.lint(expression, &PhpArray::new(), IGNORE_UNKNOWN_VARIABLES)
}

/// `registerHookable()`.
fn add(
    container: &mut ContainerBuilder,
    class: &str,
    (hook, name): (&str, &str),
    hookable: &PhpArray,
) -> Result<()> {
    let option = |name: &str| config::get(hookable, name).clone();
    let arguments = match class {
        TEMPLATE => php_array![
            hook,
            name,
            option("template"),
            option("context"),
            option("configuration"),
            option("priority"),
            option("condition"),
        ],
        COMPONENT => php_array![
            hook,
            name,
            option("component"),
            option("props"),
            option("context"),
            option("configuration"),
            option("priority"),
            option("condition"),
        ],
        DISABLED => php_array![hook, name, PhpArray::new(), PhpArray::new(), Value::Null],
        _ => {
            return Err(Error::invalid_argument(format!(
                "Unsupported hookable class \"{class}\"."
            )));
        }
    };
    let priority = if class == DISABLED {
        Value::from(0)
    } else {
        option("priority")
    };
    container
        .register(
            &format!("sylius_twig_hooks.hook.{hook}.hookable.{name}"),
            Some(class),
        )?
        .set_arguments(arguments)
        .add_tag(
            "sylius_twig_hooks.hookable",
            php_array!["priority" => priority],
        );
    Ok(())
}
