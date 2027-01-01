//! The bundles of the shop (`config/bundles.php`), and the stand-ins for
//! those without a port.
//!
//! Upstream: config/bundles.php

use std::sync::Arc;

use doctrine_bundle::DoctrineBundle;
use php2rs_compatibility_tools::value::Value;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::container_interface::ContainerInterface;
use symfony_dependency_injection::exception::Result;
use symfony_dependency_injection::extension::ExtensionInterface;
use symfony_dependency_injection::kernel::BundleInterface;
use symfony_framework_bundle::FrameworkBundle;
use symfony_framework_bundle::dependency_injection::configuration::Platform;
use symfony_monolog_bundle::MonologBundle;
use symfony_security_bundle::SecurityBundle;
use symfony_stimulus_bundle::stimulus_bundle::StimulusBundle;
use symfony_twig_bundle::TwigBundle;
use symfony_ux_autocomplete::autocomplete_bundle::AutocompleteBundle;
use symfony_ux_icons::ux_icons_bundle::UXIconsBundle;
use symfony_ux_live_component::live_component_bundle::LiveComponentBundle;
use symfony_ux_twig_component::twig_component_bundle::TwigComponentBundle;
use twig_extra_bundle::TwigExtraBundle;

use crate::classes::RecordedBundle;

/// The port of the bundle `class`, if there is one.
pub fn ported(class: &str, platform: &Platform) -> Option<Arc<dyn BundleInterface>> {
    Some(match class {
        "Symfony\\Bundle\\FrameworkBundle\\FrameworkBundle" => {
            Arc::new(FrameworkBundle::new(platform.clone()))
        }
        "Symfony\\Bundle\\MonologBundle\\MonologBundle" => Arc::new(MonologBundle::new()),
        "Symfony\\Bundle\\SecurityBundle\\SecurityBundle" => Arc::new(SecurityBundle::new()),
        "Symfony\\Bundle\\TwigBundle\\TwigBundle" => Arc::new(TwigBundle::new()),
        "Doctrine\\Bundle\\DoctrineBundle\\DoctrineBundle" => Arc::new(DoctrineBundle::new()),
        "Symfony\\UX\\TwigComponent\\TwigComponentBundle" => Arc::new(TwigComponentBundle::new()),
        "Symfony\\UX\\StimulusBundle\\StimulusBundle" => Arc::new(StimulusBundle::new()),
        "Symfony\\UX\\LiveComponent\\LiveComponentBundle" => Arc::new(LiveComponentBundle::new()),
        "Symfony\\UX\\Autocomplete\\AutocompleteBundle" => Arc::new(AutocompleteBundle::new()),
        "Symfony\\UX\\Icons\\UXIconsBundle" => Arc::new(UXIconsBundle::new()),
        "Twig\\Extra\\TwigExtraBundle\\TwigExtraBundle" => Arc::new(TwigExtraBundle::new()),
        _ => return None,
    })
}

/// A bundle without a port: it has the class, the directory and an
/// extension that takes its configuration and does nothing.
#[derive(Debug)]
pub struct StandIn(pub RecordedBundle);

impl BundleInterface for StandIn {
    fn class(&self) -> &str {
        &self.0.class
    }

    fn boot(&self) -> Result<()> {
        Ok(())
    }

    fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    fn build(&self, _container: &mut ContainerBuilder) -> Result<()> {
        Ok(())
    }

    fn get_container_extension(&self) -> Result<Option<Arc<dyn ExtensionInterface>>> {
        Ok(self
            .0
            .alias
            .as_ref()
            .map(|_| Arc::new(StandInExtension(self.0.clone())) as Arc<dyn ExtensionInterface>))
    }

    fn get_name(&self) -> String {
        let class = &self.0.class;
        class.rsplit('\\').next().unwrap_or(class).to_owned()
    }

    fn get_path(&self) -> String {
        self.0.path.clone()
    }

    fn set_container(&self, _container: Option<Arc<dyn ContainerInterface>>) {}
}

/// The extension of a [`StandIn`].
#[derive(Debug)]
struct StandInExtension(RecordedBundle);

impl ExtensionInterface for StandInExtension {
    fn class(&self) -> &str {
        self.0.extension.as_deref().unwrap_or_default()
    }

    fn load(&self, _configs: &[Value], _container: &mut ContainerBuilder) -> Result<()> {
        Ok(())
    }

    fn get_alias(&self) -> String {
        self.0.alias.clone().unwrap_or_default()
    }

    fn is_extension(&self) -> bool {
        true
    }
}
