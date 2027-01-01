//! The compiler passes of the bundle.
//!
//! Upstream: babdev/pagerfanta-bundle DependencyInjection/CompilerPass/

use package_bundle::pass::Process;
use package_bundle::registry::reference;
use package_bundle::validation::is_no_string;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::compiler::ServiceLocatorTagPass;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The passes in their order.
pub const PASSES: [(&str, Process); 2] = [
    (
        "BabDev\\PagerfantaBundle\\DependencyInjection\\CompilerPass\\RegisterPagerfantaViewsPass",
        register_views,
    ),
    (
        "BabDev\\PagerfantaBundle\\DependencyInjection\\CompilerPass\\RegisterTwigUndefinedCallablePass",
        register_undefined_callable,
    ),
];

/// The views with their alias (the service when there is none).
fn views(container: &mut ContainerBuilder) -> Result<Vec<(String, String)>> {
    let services = container.find_tagged_service_ids("pagerfanta.view", false)?;
    Ok(services
        .iter()
        .map(|(id, tags)| {
            let alias = tags
                .values()
                .next()
                .and_then(Value::as_array)
                .and_then(|attributes| config::opt_string(attributes, "alias"));
            (alias.unwrap_or_else(|| id.to_owned()), id.to_owned())
        })
        .collect())
}

/// `RegisterPagerfantaViewsPass`.
fn register_views(container: &mut ContainerBuilder) -> Result<()> {
    if !container.has_definition("pagerfanta.view_factory") {
        return Ok(());
    }
    let views = views(container)?;
    choose_sequential_view(container, &views)?;
    let factory = container.get_definition("pagerfanta.view_factory")?;
    if factory.class().as_deref()
        == Some("BabDev\\PagerfantaBundle\\View\\ContainerBackedImmutableViewFactory")
    {
        let mut locator = PhpArray::new();
        let mut services = PhpArray::new();
        for (alias, id) in views {
            locator.insert(alias.as_str(), reference(id.clone()));
            services.insert(alias.as_str(), Value::from(id));
        }
        let locator = ServiceLocatorTagPass::register(container, &locator, None)?;
        factory
            .replace_argument(0, locator)?
            .replace_argument(1, services)?;
        return Ok(());
    }
    for (alias, id) in views {
        factory.add_method_call("set", php_array![alias, reference(id)], false)?;
    }
    Ok(())
}

/// The view `<default>_sequential` is for pages without a number, when it
/// exists.
fn choose_sequential_view(
    container: &mut ContainerBuilder,
    views: &[(String, String)],
) -> Result<()> {
    if !container.has_definition("pagerfanta.twig_runtime") {
        return Ok(());
    }
    let runtime = container.get_definition("pagerfanta.twig_runtime")?;
    let default = runtime.argument(0)?;
    if !runtime.argument(3)?.is_null() || is_no_string(&default) {
        return Ok(());
    }
    let sequential = format!("{}_sequential", config::string(&default));
    if views.iter().any(|(alias, _)| *alias == sequential) {
        runtime.replace_argument(3, sequential)?;
    }
    Ok(())
}

/// `RegisterTwigUndefinedCallablePass`.
fn register_undefined_callable(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition("twig") {
        container.get_definition("twig")?.add_method_call(
            "registerUndefinedFunctionCallback",
            php_array![php_array![
                reference("pagerfanta.undefined_callable_handler"),
                "onUndefinedFunction"
            ]],
            false,
        )?;
    }
    Ok(())
}
