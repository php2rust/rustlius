//! A compiler pass that is one function, as most passes of a bundle are.
//!
//! Upstream: none

use symfony_dependency_injection::compiler::{CompilerPassInterface, Pass, PassType};
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// `process($container)` of a pass.
pub type Process = fn(&mut ContainerBuilder) -> Result<()>;

/// A pass with the name of its PHP class.
#[derive(Clone, Copy, Debug)]
struct FunctionPass {
    class: &'static str,
    process: Process,
}

impl CompilerPassInterface for FunctionPass {
    fn class(&self) -> &str {
        self.class
    }

    fn process(&mut self, container: &mut ContainerBuilder) -> Result<()> {
        (self.process)(container)
    }
}

/// `$container->addCompilerPass(new $class(), $type, $priority)`.
pub fn add_pass(
    container: &mut ContainerBuilder,
    class: &'static str,
    process: Process,
    type_: PassType,
    priority: i64,
) -> Result<()> {
    container
        .add_compiler_pass(Pass::new(FunctionPass { class, process }), type_, priority)
        .map(drop)
}

/// `$container->addCompilerPass(new $class())` for each pass.
pub fn add_passes(
    container: &mut ContainerBuilder,
    passes: &[(&'static str, Process)],
) -> Result<()> {
    for (class, process) in passes {
        add_pass(container, class, *process, PassType::BeforeOptimization, 0)?;
    }
    Ok(())
}
