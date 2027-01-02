//! What PHP's reflection says of the classes of the shop, recorded by
//! `oracle/record_container.php`.
//!
//! Upstream: none

use std::path::Path;
use std::{fs, io};

use php2rs_compatibility_tools::value::PhpArray;
use serde_json::Value as Json;
use symfony_config::composer;
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_dependency_injection::{
    env_var_classes, logger_object, recorded_classes, service_locator,
};
use symfony_framework_bundle::dependency_injection::configuration::Platform;

/// The recorded install: its classes, packages and PHP extensions.
#[derive(Debug)]
pub struct Install {
    data: Json,
    root: String,
}

/// A bundle of the recorded kernel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedBundle {
    /// The class of the bundle.
    pub class: String,
    /// Its directory.
    pub path: String,
    /// The alias of its extension.
    pub alias: Option<String>,
    /// The class of its extension.
    pub extension: Option<String>,
}

impl Install {
    /// Reads the recording `file` for the project directory `root`.
    pub fn read(file: &Path, root: &str) -> io::Result<Self> {
        let data = serde_json::from_slice(&fs::read(file)?)?;
        Ok(Self {
            data,
            root: root.to_owned(),
        })
    }

    /// Gives the packages of the install to `Composer\InstalledVersions`.
    pub fn declare_packages(&self) {
        let versions = recorded_classes::installed_versions(&self.data["versions"]);
        composer::set_installed_versions(versions.iter().map(|(n, v)| (n.as_str(), v.as_deref())));
        let packages = self.data["versions"].as_object();
        composer::set_dev_requirements(
            packages
                .into_iter()
                .flatten()
                .filter(|(_, v)| v["dev_requirement"].as_bool() == Some(true))
                .map(|(name, _)| name.as_str()),
        );
    }

    /// The PHP extensions of the install.
    pub fn platform(&self) -> Platform {
        Platform {
            extensions: self.data["extensions"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|e| e.as_str().map(str::to_owned))
                .collect(),
        }
    }

    /// The bundles of the recorded kernel, in their order.
    pub fn bundles(&self) -> Vec<RecordedBundle> {
        let text = |json: &Json| json.as_str().map(|s| s.replace("ROOT", &self.root));
        self.data["bundles"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|bundle| {
                Some(RecordedBundle {
                    class: text(&bundle["class"])?,
                    path: text(&bundle["path"])?,
                    alias: text(&bundle["alias"]),
                    extension: text(&bundle["extension"]),
                })
            })
            .collect()
    }

    /// What `config/bundles.php` returns: the environments of each bundle.
    pub fn bundles_file(&self) -> PhpArray {
        let mut file = PhpArray::new();
        for (class, environments) in self.data["bundles_file"].as_object().into_iter().flatten() {
            let mut enabled = PhpArray::new();
            for (environment, value) in environments.as_object().into_iter().flatten() {
                enabled.insert(environment.as_str(), (value.as_bool() == Some(true)).into());
            }
            file.insert(class.as_str(), enabled.into());
        }
        file
    }

    /// The classes of the install, with the Rust constructors of those
    /// that have one.
    pub fn classes(&self) -> ClassRegistry {
        let mut registry = recorded_classes::registry(&self.data["classes"], &self.root);
        env_var_classes::register_classes(&mut registry);
        service_locator::register_classes(&mut registry);
        logger_object::register_classes(&mut registry);
        registry.adopt_implementations(&symfony_framework_bundle::run_time_classes());
        registry.adopt_implementations(&symfony_security_bundle::run_time_classes());
        registry.adopt_implementations(&doctrine_bundle::services::run_time_classes());
        symfony_monolog_bundle::register_classes(&mut registry);
        symfony_twig_bundle::register_classes(&mut registry);
        twig_extra_bundle::register_classes(&mut registry);
        symfony_stimulus_bundle::dependency_injection::service_objects::register_classes(
            &mut registry,
        );
        symfony_ux_autocomplete::dependency_injection::service_objects::register_classes(
            &mut registry,
        );
        symfony_ux_icons::dependency_injection::register_classes(&mut registry);
        symfony_ux_twig_component::register_classes(&mut registry);
        symfony_ux_live_component::register_classes(&mut registry);
        symfony_ux_live_component::dependency_injection::service_objects::register_classes(
            &mut registry,
        );
        resource_bundle::register_classes(&mut registry);
        api_bundle::register_classes(&mut registry);
        api_platform_bundle::register_classes(&mut registry);
        core_bundle::register_classes(&mut registry);
        payment_bundle::register_classes(&mut registry);
        migrations_bundle::register_classes(&mut registry);
        migrations_extra_bundle::register_classes(&mut registry);
        doctrine_extensions_bundle::register_classes(&mut registry);
        theme_bundle::register_classes(&mut registry);
        twig_hooks_bundle::register_classes(&mut registry);
        // Last: the bundles registered their classes when they were made.
        php_class::service::register_classes(&mut registry);
        registry
    }
}
