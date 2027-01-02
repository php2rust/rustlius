//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/ProductOption/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\ProductOption\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .alias("initialize", "__construct")
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .method(
            "applyToAll(string $valueKey, string $translationKey): void",
            apply_to_all,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("applyToAll", "LiveAction", &[])
        .attribute("applyToAll($valueKey)", "LiveArg", &[])
        .attribute("applyToAll($translationKey)", "LiveArg", &[])
        .register();
}

/// `applyToAll()`.
fn apply_to_all(this: &Value, args: &[Value]) -> Outcome {
    let mut path = ["values".into(), args[0].clone(), "translations".into()].to_vec();
    let mut translations = this.get("formValues")?;
    for key in &path {
        translations = translations.item(key)?;
    }
    let value = translations.item(&args[1])?.item(&"value".into())?;
    path.push(Value::Null);
    path.push("value".into());
    let mut path: Vec<Option<Value>> = path.into_iter().map(Some).collect();
    for (key, _) in translations.pairs()? {
        path[3] = Some(key);
        this.assign_item("formValues", &path, value.clone())?;
    }
    Ok(Value::Null)
}
