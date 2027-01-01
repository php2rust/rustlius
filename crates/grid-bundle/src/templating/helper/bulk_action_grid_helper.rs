//! `BulkActionGridHelper`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Templating/Helper/BulkActionGridHelper.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Templating\Helper\BulkActionGridHelper";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\Renderer\BulkActionGridRendererInterface",
            r"Sylius\Component\Grid\View\GridView",
        ])
        .property("private BulkActionGridRendererInterface $bulkActionGridRenderer")
        .setter(
            "__construct(BulkActionGridRendererInterface $bulkActionGridRenderer)",
            "bulkActionGridRenderer",
        )
        .method(
            "renderBulkAction(GridView $gridView, Action $bulkAction, $data = null): string",
            render_bulk_action,
        )
        .register();
}

/// `renderBulkAction()`.
fn render_bulk_action(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let bulk_action = &args[1];
    let data = &args[2];
    this.get("bulkActionGridRenderer")?
        .call("renderBulkAction", &[grid_view, bulk_action, data])
}
