//! `GridHelper`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Templating/Helper/GridHelper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Templating\Helper\GridHelper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\Definition\Field",
            r"Sylius\Component\Grid\Definition\Filter",
            r"Sylius\Component\Grid\Renderer\GridRendererInterface",
            r"Sylius\Component\Grid\View\GridView",
        ])
        .property("private GridRendererInterface $gridRenderer")
        .setter(
            "__construct(GridRendererInterface $gridRenderer)",
            "gridRenderer",
        )
        .method(
            "renderGrid(GridView $gridView, ?string $template = null)",
            render_grid,
        )
        .method(
            "renderField(GridView $gridView, Field $field, $data)",
            render_field,
        )
        .method(
            "renderAction(GridView $gridView, Action $action, $data = null)",
            render_action,
        )
        .method(
            "renderFilter(GridView $gridView, Filter $filter)",
            render_filter,
        )
        .register();
}

/// `renderGrid()`.
fn render_grid(this: &Value, args: &[Value]) -> Outcome {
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
    this.get("gridRenderer")?
        .call("renderAction", &[grid_view, action, data])
}

/// `renderFilter()`.
fn render_filter(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let filter = &args[1];
    this.get("gridRenderer")?
        .call("renderFilter", &[grid_view, filter])
}
