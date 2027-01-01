//! `TwigGridRenderer`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Grid/Renderer/TwigGridRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Grid\Renderer\TwigGridRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Renderer\GridRendererInterface"])
        .import(&[
            r"Sylius\Bundle\ResourceBundle\Grid\Parser\OptionsParserInterface",
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\Definition\Field",
            r"Sylius\Component\Grid\Definition\Filter",
            r"Sylius\Component\Grid\Renderer\GridRendererInterface",
            r"Sylius\Component\Grid\View\GridViewInterface",
            r"Twig\Environment",
        ])
        .property("private GridRendererInterface $gridRenderer")
        .property("private Environment $twig")
        .property("private OptionsParserInterface $optionsParser")
        .property("private array $actionTemplates")
        .method(
            "__construct(\
                 GridRendererInterface $gridRenderer, Environment $twig, OptionsParserInterface \
                 $optionsParser, array $actionTemplates = [])",
            constructor,
        )
        .method(
            "render(GridViewInterface $gridView, ?string $template = null): string",
            render,
        )
        .method(
            "renderField(GridViewInterface $gridView, Field $field, $data): string",
            render_field,
        )
        .method(
            "renderAction(GridViewInterface $gridView, Action $action, $data = null): string",
            render_action,
        )
        .method(
            "renderFilter(GridViewInterface $gridView, Filter $filter): string",
            render_filter,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let grid_renderer = &args[0];
    let twig = &args[1];
    let options_parser = &args[2];
    let action_templates = &args[3];
    this.set("gridRenderer", grid_renderer.clone())?;
    this.set("twig", twig.clone())?;
    this.set("optionsParser", options_parser.clone())?;
    this.set("actionTemplates", action_templates.clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let template = &args[1];
    this.get("gridRenderer")?
        .call("render", &[grid_view, template])
}

/// `renderField()`.
fn render_field(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let field = &args[1];
    let data = &args[2];
    this.get("gridRenderer")?
        .call("renderField", &[grid_view, field, data])
}

/// `renderAction()`.
fn render_action(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let action = &args[1];
    let data = &args[2];
    if !grid_view.is_a(r"Sylius\Bundle\ResourceBundle\Grid\View\ResourceGridView") {
        return this
            .get("gridRenderer")?
            .call("renderAction", &[grid_view, action, data]);
    }
    let type_ = action.call("getType", &[])?;
    let mut template = if php::method_exists(&[action, &Value::from("getTemplate")])?.is_truthy() {
        action.call("getTemplate", &[])?
    } else {
        Value::Null
    };
    if template.is_null() {
        template = this.get("actionTemplates")?.item(&type_)?;
    }
    if template.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Missing template for action type \"%s\"."),
                &type_,
            ])?],
        )?);
    }
    let options = this.get("optionsParser")?.call(
        "parseOptions",
        &[
            &action.call("getOptions", &[])?,
            &grid_view
                .call("getRequestConfiguration", &[])?
                .call("getRequest", &[])?,
            data,
        ],
    )?;
    this.get("twig")?.call("render", &[&template, &Value::from(php_array!["grid" => grid_view.clone(), "action" => action.clone(), "data" => data.clone(), "options" => options.clone()])])
}

/// `renderFilter()`.
fn render_filter(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let filter = &args[1];
    this.get("gridRenderer")?
        .call("renderFilter", &[grid_view, filter])
}
