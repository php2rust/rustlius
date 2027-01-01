//! `TwigBulkActionGridRenderer`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Renderer/TwigBulkActionGridRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Renderer\TwigBulkActionGridRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Renderer\BulkActionGridRendererInterface"])
        .import(&[
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\View\GridViewInterface",
            r"Twig\Environment",
        ])
        .property("private Environment $twig")
        .property("private array $bulkActionTemplates")
        .method(
            "__construct(Environment $twig, array $bulkActionTemplates)",
            constructor,
        )
        .method(
            "renderBulkAction(\
                 GridViewInterface $gridView, Action $bulkAction, $data = null): string",
            render_bulk_action,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let twig = &args[0];
    let bulk_action_templates = &args[1];
    this.set("twig", twig.clone())?;
    this.set("bulkActionTemplates", bulk_action_templates.clone())?;
    Ok(Value::Null)
}

/// `renderBulkAction()`.
fn render_bulk_action(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let bulk_action = &args[1];
    let data = &args[2];
    let type_ = bulk_action.call("getType", &[])?;
    if !this.get("bulkActionTemplates")?.has_item(&type_)? {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Missing template for bulk action type \"%s\"."),
                &type_,
            ])?],
        )?);
    }
    this.get("twig")?.call("render", &[&this.get("bulkActionTemplates")?.item(&type_)?, &Value::from(php_array!["grid" => grid_view.clone(), "action" => bulk_action.clone(), "data" => data.clone()])])
}
