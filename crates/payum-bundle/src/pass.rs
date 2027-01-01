//! The compiler passes, which give the services with a tag to the
//! builder and to the registry of Payum.
//!
//! Upstream: payum/payum-bundle DependencyInjection/Compiler

use package_bundle::pass::Process;
use package_bundle::registry::{reference, require, tagged};
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::{BUILDER, STATIC_REGISTRY};

pub const PASSES: [(&str, Process); 5] = [
    (
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\BuildConfigsPass",
        add_configs,
    ),
    (
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\BuildGatewaysPass",
        |container| fill_registry(container, 0, "payum.gateway", "gateway"),
    ),
    (
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\BuildStoragesPass",
        |container| fill_registry(container, 1, "payum.storage", "model_class"),
    ),
    (
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\BuildGatewayFactoriesPass",
        |container| fill_registry(container, 2, "payum.gateway_factory", "factory"),
    ),
    (
        "Payum\\Bundle\\PayumBundle\\DependencyInjection\\Compiler\\BuildGatewayFactoriesBuilderPass",
        add_factory_builders,
    ),
];

/// The ids of the services with `tag`, by the value `name` of the tag.
fn fill_registry(
    container: &mut ContainerBuilder,
    argument: i64,
    tag: &str,
    name: &str,
) -> Result<()> {
    let mut ids = PhpArray::new();
    for (id, attributes) in tagged(container, tag)? {
        let message = format!("The {tag} tag require {name} attribute.");
        require(&attributes, &[name], message)?;
        let name = config::string(config::get(&attributes, name));
        ids.insert(name.as_str(), Value::from(id));
    }
    container
        .get_definition(STATIC_REGISTRY)?
        .replace_argument(argument, ids)?;
    Ok(())
}

fn add_factory_builders(container: &mut ContainerBuilder) -> Result<()> {
    let builders = tagged(container, "payum.gateway_factory_builder")?;
    let builder = container.get_definition(BUILDER)?;
    for (id, attributes) in builders {
        require(
            &attributes,
            &["factory"],
            "The payum.gateway_factory tag require factory attribute.",
        )?;
        let factory = config::get(&attributes, "factory").clone();
        builder.add_method_call(
            "addGatewayFactory",
            php_array![factory, reference(id)],
            false,
        )?;
    }
    Ok(())
}

/// The services for all gateways, for the gateways of a factory and for
/// one gateway.
#[derive(Default)]
struct Configs {
    core: PhpArray,
    factories: PhpArray,
    gateways: PhpArray,
}

/// `BuildConfigsPass`.
fn add_configs(container: &mut ContainerBuilder) -> Result<()> {
    let mut configs = Configs::default();
    for kind in ["action", "api", "extension"] {
        configs.add(container, kind)?;
    }
    let builder = container.get_definition(BUILDER)?;
    if container.has_definition("twig") {
        let twig = php_array!["twig.env" => reference("twig")];
        builder.add_method_call("addCoreGatewayFactoryConfig", php_array![twig], false)?;
    }
    if !configs.core.is_empty() {
        let core = php_array![configs.core];
        builder.add_method_call("addCoreGatewayFactoryConfig", core, false)?;
    }
    for (method, configs) in [
        ("addGatewayFactoryConfig", &configs.factories),
        ("addGateway", &configs.gateways),
    ] {
        for (name, config) in configs {
            let arguments = php_array![config::key(name), config.clone()];
            builder.add_method_call(method, arguments, false)?;
        }
    }
    Ok(())
}

impl Configs {
    /// `processTagData()` of the services with the tag `payum.KIND`.
    fn add(&mut self, container: &mut ContainerBuilder, kind: &str) -> Result<()> {
        let plural = if kind == "extension" {
            "extensions".to_owned()
        } else {
            format!("{kind}s")
        };
        let prepended = format!("payum.prepend_{plural}");
        for (id, attributes) in tagged(container, &format!("payum.{kind}"))? {
            let alias = config::get(&attributes, "alias");
            let name = if alias.is_truthy() {
                config::string(alias)
            } else {
                id.clone()
            };
            let name = format!("payum.{kind}.{name}");
            let add = |config: &mut PhpArray| {
                config.insert(name.as_str(), Value::from(format!("@{id}")));
                if config::truthy(&attributes, "prepend") {
                    let mut names = config::array(config, &prepended);
                    let _ = names.push(Value::from(&*name));
                    config.insert(prepended.as_str(), Value::Array(names));
                }
            };
            if config::truthy(&attributes, "all") {
                add(&mut self.core);
                continue;
            }
            for (key, configs) in [
                ("factory", &mut self.factories),
                ("gateway", &mut self.gateways),
            ] {
                if config::truthy(&attributes, key) {
                    let of = config::string(config::get(&attributes, key));
                    let mut config = config::array(configs, &of);
                    add(&mut config);
                    configs.insert(of.as_str(), Value::Array(config));
                    break;
                }
            }
        }
        Ok(())
    }
}
