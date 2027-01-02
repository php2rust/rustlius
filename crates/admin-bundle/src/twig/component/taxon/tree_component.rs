//! `TreeComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Taxon/TreeComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Taxon\TreeComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\AdminBundle\Doctrine\Query\Taxon\AllTaxonsInterface",
            r"Sylius\Component\Taxonomy\Repository\TaxonRepositoryInterface",
        ])
        .property("protected readonly AllTaxonsInterface $allTaxons")
        .property("protected readonly TaxonRepositoryInterface $taxonRepository")
        .property("protected readonly ObjectManager $taxonManager")
        .method(
            "__construct(\
                 AllTaxonsInterface $allTaxons, TaxonRepositoryInterface $taxonRepository, \
                 ObjectManager $taxonManager)",
            constructor,
        )
        .method("getTree(): array", get_tree)
        .method("moveUp(int $taxonId): void", move_up)
        .method("moveDown(int $taxonId): void", move_down)
        .method("private buildTree(array $taxons): array", build_tree)
        .attribute("", "AsLiveComponent", &[])
        .attribute("moveUp", "LiveAction", &[])
        .attribute("moveUp($taxonId)", "LiveArg", &[])
        .attribute("moveDown", "LiveAction", &[])
        .attribute("moveDown($taxonId)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("allTaxons", args[0].clone())?;
    this.set("taxonRepository", args[1].clone())?;
    this.set("taxonManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `getTree()`.
fn get_tree(this: &Value, _: &[Value]) -> Outcome {
    this.call(
        "buildTree",
        &[&this.get("allTaxons")?.call("getArrayResult", &[])?],
    )
}

/// `moveUp()`.
fn move_up(this: &Value, args: &[Value]) -> Outcome {
    let taxon_id = &args[0];
    let taxon_to_be_moved = this.get("taxonRepository")?.call("find", &[taxon_id])?;
    if ops::less(
        &Value::from(0),
        &taxon_to_be_moved.call("getPosition", &[])?,
    ) {
        taxon_to_be_moved.call(
            "setPosition",
            &[&ops::sub(
                &taxon_to_be_moved.call("getPosition", &[])?,
                &Value::from(1),
            )?],
        )?;
        this.get("taxonManager")?.call("flush", &[])?;
    }
    Ok(Value::Null)
}

/// `moveDown()`.
fn move_down(this: &Value, args: &[Value]) -> Outcome {
    let taxon_id = &args[0];
    let taxon_to_be_moved = this.get("taxonRepository")?.call("find", &[taxon_id])?;
    taxon_to_be_moved.call(
        "setPosition",
        &[&ops::add(
            &taxon_to_be_moved.call("getPosition", &[])?,
            &Value::from(1),
        )?],
    )?;
    this.get("taxonManager")?.call("flush", &[])?;
    Ok(Value::Null)
}

/// `buildTree()`.
fn build_tree(_: &Value, args: &[Value]) -> Outcome {
    let taxons = &args[0];
    let mut tree = Value::from(PhpArray::new());
    let mut children = Value::from(PhpArray::new());
    for (_, taxon) in taxons.pairs()? {
        let tree_child = Value::from(
            php_array!["id" => taxon.item(&Value::from("id"))?, "name" => taxon.item(&Value::from("name"))?, "enabled" => taxon.item(&Value::from("enabled"))?.is_truthy(), "children" => match children.item(&taxon.item(&Value::from("id"))?)? { Value::Null => Value::from(PhpArray::new()), value => value }],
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
