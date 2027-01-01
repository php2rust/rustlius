//! `TaxonTreeRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/TaxonomyBundle/Repository/TaxonTreeRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\TaxonomyBundle\Repository\TaxonTreeRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\TaxonomyBundle\Repository\TaxonTreeRepositoryInterface"])
        .import(&[r"Gedmo\Tree\Entity\Repository\NestedTreeRepository"])
        .property("private NestedTreeRepository $nestedTreeRepository")
        .method(
            "__construct(NestedTreeRepository $nestedTreeRepository)",
            constructor,
        )
        .method(
            "children(\
                 ?object $node = null, bool $direct = false, array|string|null $sortByField = \
                 null, array|string $direction = 'ASC', bool $includeNode = false): array|null",
            children,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("nestedTreeRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `children()`.
fn children(this: &Value, args: &[Value]) -> Outcome {
    let node = &args[0];
    let direct = &args[1];
    let sort_by_field = &args[2];
    let direction = &args[3];
    let include_node = &args[4];
    this.get("nestedTreeRepository")?.call(
        "children",
        &[node, direct, sort_by_field, direction, include_node],
    )
}
