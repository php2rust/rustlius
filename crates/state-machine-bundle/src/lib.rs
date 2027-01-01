//! Port of sylius/state-machine-abstraction: one interface for the state
//! machines of the shop. The adapter of winzou/state-machine is not
//! ported.
//!
//! Upstream: sylius/state-machine-abstraction

pub mod composite_state_machine;
pub mod exception;
pub mod symfony_workflow_adapter;
pub mod transition;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::exception::Result;

/// The bundle of sylius/state-machine-abstraction.
#[derive(Debug)]
pub struct SyliusStateMachineAbstractionBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusStateMachineAbstractionBundle {
    const CLASS: &'static str =
        "Sylius\\Abstraction\\StateMachine\\SyliusStateMachineAbstractionBundle";
    const EXTENSION: &'static str = "Sylius\\Abstraction\\StateMachine\\DependencyInjection\\SyliusStateMachineAbstractionExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Abstraction/StateMachine";
    const CONFIG: &'static str = "config";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        twig::declare();
        exception::declare();
        composite_state_machine::declare();
        symfony_workflow_adapter::declare();
        transition::declare();
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new("sylius_state_machine_abstraction")?;
        let root = tree.get_root_node().add_defaults_if_not_set().children();
        root.scalar_node("default_adapter")?
            .default_value("symfony_workflow")?;
        root.array_node("graphs_to_adapters_mapping", None)?
            .use_attribute_as_key("graph_name", true)
            .scalar_prototype()?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.load("services")?;
        for name in ["default_adapter", "graphs_to_adapters_mapping"] {
            services.container().set_parameter(
                &format!("sylius_abstraction.state_machine.{name}"),
                config::get(config, name).clone(),
            )?;
        }
        Ok(())
    }
}
