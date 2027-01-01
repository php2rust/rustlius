//! The bundles of the shop (`config/bundles.php`), and the stand-ins for
//! those without a port.
//!
//! Upstream: config/bundles.php

use std::sync::Arc;

use addressing_bundle::SyliusAddressingBundle;
use admin_bundle::SyliusAdminBundle;
use api_bundle::SyliusApiBundle;
use api_platform_bundle::ApiPlatformBundle;
use attribute_bundle::SyliusAttributeBundle;
use channel_bundle::SyliusChannelBundle;
use core_bundle::SyliusCoreBundle;
use currency_bundle::SyliusCurrencyBundle;
use customer_bundle::SyliusCustomerBundle;
use doctrine_bundle::DoctrineBundle;
use doctrine_extensions_bundle::StofDoctrineExtensionsBundle;
use encore_bundle::WebpackEncoreBundle;
use fixtures_bundle::SyliusFixturesBundle;
use flysystem_bundle::FlysystemBundle;
use grid_bundle::SyliusGridBundle;
use imagine_bundle::ImagineBundle;
use inventory_bundle::SyliusInventoryBundle;
use jwt_bundle::JwtAuthenticationBundle;
use locale_bundle::SyliusLocaleBundle;
use mailer_bundle::SyliusMailerBundle;
use menu_bundle::KnpMenuBundle;
use migrations_bundle::DoctrineMigrationsBundle;
use migrations_extra_bundle::SyliusLabsDoctrineMigrationsExtraBundle;
use money_bundle::SyliusMoneyBundle;
use order_bundle::SyliusOrderBundle;
use package_bundle::{Package, PackageBundle};
use pagerfanta_bundle::BabDevPagerfantaBundle;
use payment_bundle::SyliusPaymentBundle;
use payum_bundle::PayumBundle;
use php2rs_compatibility_tools::value::Value;
use product_bundle::SyliusProductBundle;
use promotion_bundle::SyliusPromotionBundle;
use resource_bundle::SyliusResourceBundle;
use review_bundle::SyliusReviewBundle;
use shipping_bundle::SyliusShippingBundle;
use shop_bundle::SyliusShopBundle;
use shop_payum_bundle::SyliusPayumBundle;
use shop_twig_extra_bundle::SyliusTwigExtraBundle;
use state_machine_bundle::SyliusStateMachineAbstractionBundle;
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
use taxation_bundle::SyliusTaxationBundle;
use taxonomy_bundle::SyliusTaxonomyBundle;
use theme_bundle::SyliusThemeBundle;
use twig_extra_bundle::TwigExtraBundle;
use twig_hooks_bundle::SyliusTwigHooksBundle;
use ui_bundle::SyliusUiBundle;
use user_bundle::SyliusUserBundle;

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
        SyliusResourceBundle::CLASS => Arc::new(PackageBundle::<SyliusResourceBundle>::new()),
        SyliusAddressingBundle::CLASS => Arc::new(PackageBundle::<SyliusAddressingBundle>::new()),
        SyliusAttributeBundle::CLASS => Arc::new(PackageBundle::<SyliusAttributeBundle>::new()),
        SyliusChannelBundle::CLASS => Arc::new(PackageBundle::<SyliusChannelBundle>::new()),
        SyliusCurrencyBundle::CLASS => Arc::new(PackageBundle::<SyliusCurrencyBundle>::new()),
        SyliusCustomerBundle::CLASS => Arc::new(PackageBundle::<SyliusCustomerBundle>::new()),
        SyliusInventoryBundle::CLASS => Arc::new(PackageBundle::<SyliusInventoryBundle>::new()),
        SyliusLocaleBundle::CLASS => Arc::new(PackageBundle::<SyliusLocaleBundle>::new()),
        SyliusMoneyBundle::CLASS => Arc::new(PackageBundle::<SyliusMoneyBundle>::new()),
        SyliusOrderBundle::CLASS => Arc::new(PackageBundle::<SyliusOrderBundle>::new()),
        SyliusPaymentBundle::CLASS => Arc::new(PackageBundle::<SyliusPaymentBundle>::new()),
        SyliusProductBundle::CLASS => Arc::new(PackageBundle::<SyliusProductBundle>::new()),
        SyliusPromotionBundle::CLASS => Arc::new(PackageBundle::<SyliusPromotionBundle>::new()),
        SyliusReviewBundle::CLASS => Arc::new(PackageBundle::<SyliusReviewBundle>::new()),
        SyliusShippingBundle::CLASS => Arc::new(PackageBundle::<SyliusShippingBundle>::new()),
        SyliusTaxationBundle::CLASS => Arc::new(PackageBundle::<SyliusTaxationBundle>::new()),
        SyliusTaxonomyBundle::CLASS => Arc::new(PackageBundle::<SyliusTaxonomyBundle>::new()),
        SyliusUserBundle::CLASS => Arc::new(PackageBundle::<SyliusUserBundle>::new()),
        SyliusStateMachineAbstractionBundle::CLASS => {
            Arc::new(PackageBundle::<SyliusStateMachineAbstractionBundle>::new())
        }
        SyliusMailerBundle::CLASS => Arc::new(PackageBundle::<SyliusMailerBundle>::new()),
        SyliusUiBundle::CLASS => Arc::new(PackageBundle::<SyliusUiBundle>::new()),
        SyliusCoreBundle::CLASS => Arc::new(PackageBundle::<SyliusCoreBundle>::new()),
        SyliusPayumBundle::CLASS => Arc::new(PackageBundle::<SyliusPayumBundle>::new()),
        SyliusAdminBundle::CLASS => Arc::new(PackageBundle::<SyliusAdminBundle>::new()),
        SyliusShopBundle::CLASS => Arc::new(PackageBundle::<SyliusShopBundle>::new()),
        SyliusApiBundle::CLASS => Arc::new(PackageBundle::<SyliusApiBundle>::new()),
        SyliusLabsDoctrineMigrationsExtraBundle::CLASS => {
            Arc::new(PackageBundle::<SyliusLabsDoctrineMigrationsExtraBundle>::new())
        }
        SyliusTwigExtraBundle::CLASS => Arc::new(PackageBundle::<SyliusTwigExtraBundle>::new()),
        StofDoctrineExtensionsBundle::CLASS => {
            Arc::new(PackageBundle::<StofDoctrineExtensionsBundle>::new())
        }
        SyliusFixturesBundle::CLASS => Arc::new(PackageBundle::<SyliusFixturesBundle>::new()),
        BabDevPagerfantaBundle::CLASS => Arc::new(PackageBundle::<BabDevPagerfantaBundle>::new()),
        DoctrineMigrationsBundle::CLASS => {
            Arc::new(PackageBundle::<DoctrineMigrationsBundle>::new())
        }
        KnpMenuBundle::CLASS => Arc::new(PackageBundle::<KnpMenuBundle>::new()),
        SyliusTwigHooksBundle::CLASS => Arc::new(PackageBundle::<SyliusTwigHooksBundle>::new()),
        FlysystemBundle::CLASS => Arc::new(PackageBundle::<FlysystemBundle>::new()),
        SyliusGridBundle::CLASS => Arc::new(PackageBundle::<SyliusGridBundle>::new()),
        SyliusThemeBundle::CLASS => Arc::new(PackageBundle::<SyliusThemeBundle>::new()),
        WebpackEncoreBundle::CLASS => Arc::new(PackageBundle::<WebpackEncoreBundle>::new()),
        JwtAuthenticationBundle::CLASS => Arc::new(PackageBundle::<JwtAuthenticationBundle>::new()),
        ImagineBundle::CLASS => Arc::new(PackageBundle::<ImagineBundle>::new()),
        PayumBundle::CLASS => Arc::new(PackageBundle::<PayumBundle>::new()),
        ApiPlatformBundle::CLASS => Arc::new(PackageBundle::<ApiPlatformBundle>::new()),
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
