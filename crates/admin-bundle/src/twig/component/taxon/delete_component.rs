//! `DeleteComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Taxon/DeleteComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Taxon\DeleteComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ux_components::component_tools::component_tools)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[r"Symfony\Component\Security\Csrf\CsrfTokenManagerInterface"])
        .property("string $taxonId = ''")
        .property("protected readonly ?CsrfTokenManagerInterface $csrfTokenManager")
        .method(
            "__construct(?CsrfTokenManagerInterface $csrfTokenManager)",
            constructor,
        )
        .method("delete(string $taxonId): void", delete)
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$taxonId",
            "ExposeInTemplate",
            &[("name", "taxon_id".into())],
        )
        .attribute("delete", "LiveAction", &[])
        .attribute("delete($taxonId)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("csrfTokenManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `delete()`.
fn delete(this: &Value, args: &[Value]) -> Outcome {
    let taxon_id = &args[0];
    this.set("taxonId", taxon_id.clone())?;
    this.call("dispatchBrowserEvent", &[&Value::from("sylius_admin:taxon:open_delete_modal"), &Value::from(php_array!["csrfToken" => match this.get("csrfTokenManager")? { Value::Null => Value::Null, object => object.call("getToken", &[taxon_id])?.call("getValue", &[])? }])])?;
    Ok(Value::Null)
}
