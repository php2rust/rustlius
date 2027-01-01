//! The compiler passes.
//!
//! Upstream: liip/imagine-bundle DependencyInjection/Compiler

use package_bundle::pass::Process;
use package_bundle::registry::{reference, tagged};
use php2rs_compatibility_tools::value::json::decode_assoc;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::{ContainerBuilder, EnvFormat};
use symfony_dependency_injection::exception::{Error, Result};

use crate::FILTER_RUNTIME;

/// The tags of the services that the managers know.
pub const FILTER_LOADER: &str = "liip_imagine.filter.loader";
pub const POST_PROCESSOR: &str = "liip_imagine.filter.post_processor";
pub const BINARY_LOADER: &str = "liip_imagine.binary.loader";

const FILTER_MANAGER: &str = "liip_imagine.filter.manager";
const VERSION: &str = "assets._version__default";
/// The depth of `json_decode()`.
const JSON_DEPTH: usize = 512;

/// The passes before the optimization, in order. The reader of EXIF data
/// is part of the program, thus `MetadataReaderCompilerPass` has nothing
/// to replace.
pub const PASSES: [(&str, Process); 7] = [
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\NonFunctionalFilterExceptionPass",
        refuse_old_filters,
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\DriverCompilerPass",
        check_driver,
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\LoadersCompilerPass",
        |container| {
            let manager = "liip_imagine.data.manager";
            add_to_manager(container, manager, "addLoader", BINARY_LOADER, "loader")
        },
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\FiltersCompilerPass",
        |container| {
            add_to_manager(
                container,
                FILTER_MANAGER,
                "addLoader",
                FILTER_LOADER,
                "loader",
            )
        },
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\PostProcessorsCompilerPass",
        |container| {
            add_to_manager(
                container,
                FILTER_MANAGER,
                "addPostProcessor",
                POST_PROCESSOR,
                "post_processor",
            )
        },
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\ResolversCompilerPass",
        |container| {
            let (manager, tag) = ("liip_imagine.cache.manager", "liip_imagine.cache.resolver");
            add_to_manager(container, manager, "addResolver", tag, "resolver")
        },
    ),
    (
        "Liip\\ImagineBundle\\DependencyInjection\\Compiler\\MaybeSetMimeServicesAsAliasesCompilerPass",
        use_mime_types,
    ),
];

/// Call `method` of `manager` with each service that has `tag`, and with
/// its name: the value `name` of its first tag, else its id.
fn add_to_manager(
    container: &mut ContainerBuilder,
    manager: &str,
    method: &str,
    tag: &str,
    name: &str,
) -> Result<()> {
    let mut seen: Vec<String> = Vec::new();
    for (id, attributes) in tagged(container, tag)? {
        if seen.contains(&id) || !container.has_definition(manager) {
            continue;
        }
        let name = config::opt_string(&attributes, name).unwrap_or_else(|| id.clone());
        container.get_definition(manager)?.add_method_call(
            method,
            php_array![name, reference(&*id)],
            false,
        )?;
        seen.push(id);
    }
    Ok(())
}

/// `NonFunctionalFilterExceptionPass`: two filters that need the
/// directory of the kernel, which Symfony does not have now.
fn refuse_old_filters(container: &mut ContainerBuilder) -> Result<()> {
    let sets = container.get_parameter("liip_imagine.filter_sets")?;
    for set in sets.as_array().into_iter().flat_map(PhpArray::values) {
        let Some(filters) = config::at(set, "filters").as_array() else {
            continue;
        };
        for name in filters.keys().map(config::key) {
            if name == "paste" || name == "watermark" {
                return Err(Error::invalid_argument(format!(
                    "The \"{name}\" filter no longer works in Symfony 5.0. Please use \"{name}_image\" and adapt the \"image\" option to be relative to the \"%kernel.project_dir%\" instead of \"%kernel.root_dir%\"."
                )));
            }
        }
    }
    for name in ["watermark", "paste"] {
        container.remove_definition(&format!("{FILTER_LOADER}.{name}"));
    }
    Ok(())
}

/// `DriverCompilerPass`.
fn check_driver(container: &mut ContainerBuilder) -> Result<()> {
    let driver = config::string(&container.get_parameter("liip_imagine.driver_service")?);
    if container.has_definition(&driver) {
        Ok(())
    } else {
        Err(Error::invalid_argument(format!(
            "Specified driver '{driver}' is not defined."
        )))
    }
}

/// `MaybeSetMimeServicesAsAliasesCompilerPass`.
fn use_mime_types(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_definition("mime_types") {
        for id in [
            "liip_imagine.mime_type_guesser",
            "liip_imagine.extension_guesser",
        ] {
            container.remove_definition(id);
            container.set_alias(id, "mime_types")?;
        }
    }
    Ok(())
}

/// `AssetsVersionCompilerPass`: the filter of the templates removes the
/// version that the function `asset()` adds.
pub fn set_assets_version(container: &mut ContainerBuilder) -> Result<()> {
    const MANIFEST: &str =
        "Symfony\\Component\\Asset\\VersionStrategy\\JsonManifestVersionStrategy";
    const STATIC: &str = "Symfony\\Component\\Asset\\VersionStrategy\\StaticVersionStrategy";
    if !container.has(VERSION) || !container.has_definition(FILTER_RUNTIME) {
        return Ok(());
    }
    let runtime = container.get_definition(FILTER_RUNTIME)?;
    if !runtime.argument(1)?.is_null() {
        return Ok(());
    }
    let strategy = container.find_definition(VERSION)?;
    let class = strategy.class().unwrap_or_default();
    let is = |parent: &str| class == parent || container.class_registry().is_a(&class, parent);
    let is_manifest = is(MANIFEST);
    if !is_manifest && !is(STATIC) {
        return Ok(());
    }
    let version = strategy.argument(0)?;
    let format = strategy.argument(1)?;
    let format = container.resolve_env_placeholders(format, &EnvFormat::Placeholder, None)?;
    if format.is_truthy() && !config::string(&format).ends_with("?%%s") {
        return Ok(());
    }
    runtime.set_argument(1, version.clone());
    if is_manifest {
        let manifest = std::fs::read(config::string(&version))
            .ok()
            .and_then(|json| decode_assoc(&json, JSON_DEPTH, false).ok());
        if let Some(manifest @ Value::Array(_)) = manifest {
            runtime.set_argument(1, Value::Null);
            runtime.set_argument(2, manifest);
        }
    }
    Ok(())
}
