//! `payum/core Payum/Core/Bridge`.
//!
//! Upstream: payum/core Payum/Core/Bridge

pub mod doctrine;
pub mod httplug;
pub mod plain_php;
pub mod psr;
pub mod spl;
pub mod symfony;
pub mod twig;

/// Registers the classes, each after its parent.
pub(crate) fn declare() {
    doctrine::declare();
    httplug::declare();
    plain_php::declare();
    psr::declare();
    spl::declare();
    symfony::declare();
    twig::declare();
}
