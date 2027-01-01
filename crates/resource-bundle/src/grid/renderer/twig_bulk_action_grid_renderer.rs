//! `TwigBulkActionGridRenderer`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/Renderer/TwigBulkActionGridRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\Renderer\TwigBulkActionGridRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Renderer\BulkActionGridRendererInterface"])
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Grid\Parser\OptionsParserInterface",
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\View\GridViewInterface",
            r"Twig\Environment",
        ])
        .property("private Environment $twig")
        .property("private OptionsParserInterface $optionsParser")
        .property("private array $bulkActionTemplates")
        .method(
            "__construct(\
                 Environment $twig, OptionsParserInterface $optionsParser, array \
                 $bulkActionTemplates = [])",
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
    let options_parser = &args[1];
    let bulk_action_templates = &args[2];
    this.set("twig", twig.clone())?;
    this.set("optionsParser", options_parser.clone())?;
    this.set("bulkActionTemplates", bulk_action_templates.clone())?;
    Ok(Value::Null)
}

/// `renderBulkAction()`.
fn render_bulk_action(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let bulk_action = &args[1];
    let data = &args[2];
    assert::is_instance_of(&[
        grid_view,
        &Value::from(r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridView"),
    ])?;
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
    let options = this.get("optionsParser")?.call(
        "parseOptions",
        &[
            &bulk_action.call("getOptions", &[])?,
            &grid_view
                .call("getRequestConfiguration", &[])?
                .call("getRequest", &[])?,
            data,
        ],
    )?;
    this.get("twig")?.call("render", &[&this.get("bulkActionTemplates")?.item(&type_)?, &Value::from(php_array!["grid" => grid_view.clone(), "action" => bulk_action.clone(), "data" => data.clone(), "options" => options.clone()])])
}
