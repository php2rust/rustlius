//! `FilesystemConfigurationSourceFactory`.
//!
//! Upstream: sylius/theme-bundle/src/Configuration/Filesystem/FilesystemConfigurationSourceFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\FilesystemConfigurationSourceFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationSourceFactoryInterface",
        ])
        .import(&[
            r"Symfony\Component\Config\Definition\Builder\ArrayNodeDefinition",
            r"Symfony\Component\DependencyInjection\ContainerBuilder",
            r"Symfony\Component\DependencyInjection\Definition",
        ])
        .method(
            "buildConfiguration(ArrayNodeDefinition $node): void",
            build_configuration,
        )
        .method(
            "initializeSource(ContainerBuilder $container, array $config): Definition",
            initialize_source,
        )
        .method("getName(): string", get_name)
        .register();
}

/// `buildConfiguration()`.
fn build_configuration(_: &Value, args: &[Value]) -> Outcome {
    let node = &args[0];
    let filesystem_node = node
        .call(
            "fixXmlConfig",
            &[&Value::from("directory"), &Value::from("directories")],
        )?
        .call("children", &[])?;
    filesystem_node
        .call("scalarNode", &[&Value::from("filename")])?
        .call("defaultValue", &[&Value::from("composer.json")])?
        .call("cannotBeEmpty", &[])?;
    filesystem_node
        .call("scalarNode", &[&Value::from("scan_depth")])?
        .call(
            "info",
            &[&Value::from(
                "Restrict depth to scan for configuration file inside theme folder",
            )],
        )?
        .call("defaultValue", &[&Value::from(1)])?;
    filesystem_node
        .call("arrayNode", &[&Value::from("directories")])?
        .call(
            "defaultValue",
            &[&Value::from(php_array!["%kernel.project_dir%/themes"])],
        )?
        .call("requiresAtLeastOneElement", &[])?
        .call("performNoDeepMerging", &[])?
        .call("prototype", &[&Value::from("scalar")])?;
    Ok(Value::Null)
}

/// `initializeSource()`.
fn initialize_source(_: &Value, args: &[Value]) -> Outcome {
    let config = &args[1];
    let recursive_file_locator = construct(
        r"Symfony\Component\DependencyInjection\Definition",
        &[
            &Value::from(r"Sylius\Bundle\ThemeBundle\Locator\RecursiveFileLocator"),
            &Value::from(php_array![
                construct(
                    r"Symfony\Component\DependencyInjection\Reference",
                    &[&Value::from(
                        r"Sylius\Bundle\ThemeBundle\Factory\FinderFactoryInterface"
                    )]
                )?,
                config.item(&Value::from("directories"))?,
                config.item(&Value::from("scan_depth"))?
            ]),
        ],
    )?;
    let configuration_loader = construct(
        r"Symfony\Component\DependencyInjection\Definition",
        &[
            &Value::from(
                r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\ProcessingConfigurationLoader",
            ),
            &Value::from(php_array![
                construct(
                    r"Symfony\Component\DependencyInjection\Definition",
                    &[
                        &Value::from(
                            r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\JsonFileConfigurationLoader"
                        ),
                        &Value::from(php_array![construct(
                            r"Symfony\Component\DependencyInjection\Reference",
                            &[&Value::from(
                                r"Sylius\Bundle\ThemeBundle\Filesystem\FilesystemInterface"
                            )]
                        )?])
                    ]
                )?,
                construct(
                    r"Symfony\Component\DependencyInjection\Reference",
                    &[&Value::from(
                        r"Sylius\Bundle\ThemeBundle\Configuration\ConfigurationProcessorInterface"
                    )]
                )?
            ]),
        ],
    )?;
    construct(
        r"Symfony\Component\DependencyInjection\Definition",
        &[
            &Value::from(
                r"Sylius\Bundle\ThemeBundle\Configuration\Filesystem\FilesystemConfigurationProvider",
            ),
            &Value::from(php_array![
                recursive_file_locator.clone(),
                configuration_loader.clone(),
                config.item(&Value::from("filename"))?
            ]),
        ],
    )
}

/// `getName()`.
fn get_name(_: &Value, _: &[Value]) -> Outcome {
    Ok("filesystem".into())
}
