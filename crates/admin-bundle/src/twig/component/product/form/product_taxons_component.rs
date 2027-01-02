//! `ProductTaxonsComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product/Form/ProductTaxonsComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Product\Form\ProductTaxonsComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Sylius\Bundle\AdminBundle\Doctrine\Query\Taxon\AllTaxonsInterface"])
        .property("protected readonly AllTaxonsInterface $allTaxons")
        .method("__construct(AllTaxonsInterface $allTaxons)", constructor)
        .method("getTree(): array", get_tree)
        .method("private buildTree(array $taxons): array", build_tree)
        .attribute("", "AsTwigComponent", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("allTaxons", args[0].clone())?;
    Ok(Value::Null)
}

/// `getTree()`.
fn get_tree(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "buildTree",
        &[&this.get("allTaxons")?.call("getArrayResult", &[])?],
    )
}

/// `buildTree()`.
fn build_tree(_: &Value, args: &[Value]) -> Outcome {
    let taxons = &args[0];
    let mut tree = Value::from(PhpArray::new());
    let mut children = Value::from(PhpArray::new());
    for (_, taxon) in taxons.pairs()? {
        let tree_child = Value::from(
            php_array!["id" => taxon.item(&Value::from("code"))?, "name" => taxon.item(&Value::from("name"))?, "children" => match children.item(&taxon.item(&Value::from("id"))?)? { Value::Null => Value::from(PhpArray::new()), value => value }],
        );
        if taxon.item(&Value::from("parent_id"))?.is_null() {
            php::assign(&mut tree, &[None], tree_child.clone())?;
        } else {
            php::assign(
                &mut children,
                &[Some(taxon.item(&Value::from("parent_id"))?), None],
                tree_child.clone(),
            )?;
        }
    }
    Ok(tree)
}
