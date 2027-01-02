//! `RenderEntityWithTemplateComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Shared/RenderEntityWithTemplateComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Twig\Component\Shared\RenderEntityWithTemplateComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(twig_hooks_bundle::twig::component::hookable_component::hookable_component)
        .import(&[r"Doctrine\ORM\EntityManagerInterface"])
        .property("?string $entity = null")
        .property("?string $template = null")
        .property("mixed $identifier = null")
        .property("protected EntityManagerInterface $entityManager")
        .method(
            "__construct(EntityManagerInterface $entityManager)",
            constructor,
        )
        .method("getEntity(): object", get_entity)
        .attribute(
            "getEntity",
            "ExposeInTemplate",
            &[("name", "entity".into())],
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `getEntity()`.
fn get_entity(this: &Value, _: &[Value]) -> Outcome {
    this.get("entityManager")?
        .call("find", &[&this.get("entity")?, &this.get("identifier")?])
}
