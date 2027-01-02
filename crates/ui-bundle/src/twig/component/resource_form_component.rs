//! `ResourceFormComponent` and `ResourceFormComponentTrait`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UiBundle/Twig/Component/ResourceFormComponent.php src/Sylius/Bundle/UiBundle/Twig/Component/ResourceFormComponentTrait.php

use php_class::prelude::*;

use super::live_collection::live_collection;
use super::template_prop::template_prop;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UiBundle\Twig\Component\ResourceFormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(live_collection)
        .uses(template_prop)
        .uses(resource_form_component)
        .alias("initialize", "__construct")
        .attribute("", "AsLiveComponent", &[])
        .register();
}

/// Adds the members of the trait.
pub fn resource_form_component(class: Class) -> Class {
    class
        .uses(ux_components::component_with_form::component_with_form)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .property(r"?\Sylius\Resource\Model\ResourceInterface $resource = null")
        .property(
            r"protected \Sylius\Resource\Doctrine\Persistence\RepositoryInterface $repository",
        )
        .property(r"protected \Symfony\Component\Form\FormFactoryInterface $formFactory")
        .property("protected string $resourceClass")
        .property("protected string $formClass")
        .method(
            r"hydrateResource(mixed $value): ?\Sylius\Resource\Model\ResourceInterface",
            hydrate_resource,
        )
        .method(
            r"dehydrateResource(\Sylius\Resource\Model\ResourceInterface|null $resource): mixed",
            dehydrate_resource,
        )
        .method(
            "protected initialize(\
                 \\Sylius\\Resource\\Doctrine\\Persistence\\RepositoryInterface $repository, \
                 \\Symfony\\Component\\Form\\FormFactoryInterface $formFactory, string \
                 $resourceClass, string $formClass)",
            initialize,
        )
        .method(
            r"protected instantiateForm(): \Symfony\Component\Form\FormInterface",
            instantiate_form,
        )
        .method(
            r"protected createResource(): \Sylius\Resource\Model\ResourceInterface",
            create_resource,
        )
        .attribute(
            "$resource",
            "LiveProp",
            &[
                ("hydrateWith", "hydrateResource".into()),
                ("dehydrateWith", "dehydrateResource".into()),
            ],
        )
}

/// `hydrateResource()`.
fn hydrate_resource(this: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if !value.is_truthy() {
        return this.call("createResource", &[]);
    }
    this.get("repository")?.call("find", &[value])
}

/// `dehydrateResource()`.
fn dehydrate_resource(_: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    Ok(match resource.clone() {
        Value::Null => Value::Null,
        object => object.call("getId", &[])?,
    })
}

/// `initialize()`.
fn initialize(this: &Value, args: &[Value]) -> Outcome {
    let repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.set("repository", repository.clone())?;
    this.set("formFactory", form_factory.clone())?;
    this.set("resourceClass", resource_class.clone())?;
    this.set("formClass", form_class.clone())?;
    Ok(Value::Null)
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?
        .call("create", &[&this.get("formClass")?, &this.get("resource")?])
}

/// `createResource()`.
fn create_resource(this: &Value, _: &[Value]) -> Outcome {
    construct(&this.get("resourceClass")?.text()?, &[])
}
