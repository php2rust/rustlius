//! `ContainerAwareTrait`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/ContainerAwareTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn container_aware(class: Class) -> Class {
    class
.property(r"protected ?\Symfony\Component\DependencyInjection\ContainerInterface $container = null")
.setter("setContainer(\
                 ?\\Symfony\\Component\\DependencyInjection\\ContainerInterface $container = \
                 null): void", "container")
}
