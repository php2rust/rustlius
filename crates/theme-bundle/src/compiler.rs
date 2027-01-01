//! The compiler passes of the bundle.
//!
//! Upstream: sylius/theme-bundle
//! src/Translation/DependencyInjection/Compiler/

use package_bundle::pass::Process;
use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::Result;

/// The passes in their order.
pub const PASSES: [(&str, Process); 3] = [
    (
        "Sylius\\Bundle\\ThemeBundle\\Translation\\DependencyInjection\\Compiler\\TranslatorFallbackLocalesPass",
        copy_fallback_locales,
    ),
    (
        "Sylius\\Bundle\\ThemeBundle\\Translation\\DependencyInjection\\Compiler\\TranslatorLoaderProviderPass",
        fill_loaders,
    ),
    (
        "Sylius\\Bundle\\ThemeBundle\\Translation\\DependencyInjection\\Compiler\\TranslatorResourceProviderPass",
        fill_resources,
    ),
];

const TRANSLATOR: &str = "translator.default";

fn copy_fallback_locales(container: &mut ContainerBuilder) -> Result<()> {
    const METHOD: &str = "setFallbackLocales";
    let (Ok(from), Ok(to)) = (
        container.find_definition(TRANSLATOR),
        container.find_definition("Sylius\\Bundle\\ThemeBundle\\Translation\\Translator"),
    ) else {
        return Ok(());
    };
    for call in from.method_calls().values().filter_map(Value::as_array) {
        let mut parts = call.values();
        if parts.next().map(config::string).as_deref() == Some(METHOD) {
            let arguments = parts.next().and_then(Value::as_array);
            to.add_method_call(METHOD, arguments.cloned().unwrap_or_default(), false)?;
        }
    }
    Ok(())
}

fn fill_loaders(container: &mut ContainerBuilder) -> Result<()> {
    let Ok(provider) = container.find_definition(
        "Sylius\\Bundle\\ThemeBundle\\Translation\\Provider\\Loader\\TranslatorLoaderProviderInterface",
    ) else {
        return Ok(());
    };
    let mut loaders = PhpArray::new();
    let services = container.find_tagged_service_ids("translation.loader", false)?;
    for (id, tags) in services.iter() {
        container.find_definition(id)?.set_lazy(true);
        let tag = tags.values().next().and_then(Value::as_array);
        let tag = tag.cloned().unwrap_or_default();
        for name in ["alias", "legacy-alias"] {
            if let Some(alias) = config::opt_string(&tag, name) {
                loaders.insert(alias.as_str(), reference(id));
            }
        }
    }
    provider.replace_argument(0, loaders)?;
    Ok(())
}

fn fill_resources(container: &mut ContainerBuilder) -> Result<()> {
    let (Ok(translator), Ok(provider)) = (
        container.find_definition(TRANSLATOR),
        container.find_definition(
            "Sylius\\Bundle\\ThemeBundle\\Translation\\Provider\\Resource\\SymfonyTranslatorResourceProvider",
        ),
    ) else {
        return Ok(());
    };
    let own = provider
        .argument(0)?
        .as_array()
        .cloned()
        .unwrap_or_default();
    let resources = own.values().cloned().chain(resource_files(&translator));
    provider.replace_argument(0, PhpArray::list(resources))?;
    Ok(())
}

/// `extractResourcesFilesFromSymfonyTranslator()`.
fn resource_files(translator: &Definition) -> Vec<Value> {
    let files = [3, 4].into_iter().find_map(|index| {
        let options = translator.argument(index).ok()?;
        let options = options.as_array()?;
        config::isset(options, "resource_files").then(|| config::array(options, "resource_files"))
    });
    files
        .unwrap_or_else(|| php_array![])
        .values()
        .filter_map(Value::as_array)
        .flat_map(|files| files.values().cloned().collect::<Vec<_>>())
        .collect()
}
