//! `GridConfigurationSortingHandler`.
//!
//! Upstream: sylius/grid-bundle/src/Component/Configuration/GridConfigurationSortingHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\Grid\Configuration\GridConfigurationSortingHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Component\Grid\Configuration\GridConfigurationSortingHandlerInterface",
        ])
        .method("handle(array $gridConfiguration): array", handle)
        .register();
}

/// `handle()`.
fn handle(_: &Value, args: &[Value]) -> Outcome {
    let mut grid_configuration = args[0].clone();
    if !grid_configuration.has_item(&Value::from("sorting"))? {
        return Ok(grid_configuration);
    }
    for (sorting, _) in grid_configuration.item(&Value::from("sorting"))?.pairs()? {
        let fields = match grid_configuration.item(&Value::from("fields"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        };
        assert::key_exists(&[
            &fields,
            &sorting,
            &php::sprintf(&[
                &Value::from(
                    "Missing configuration for field \"%s\". You can not sort by fields that are \
                 not configured.",
                ),
                &sorting,
            ])?,
        ])?;
        if grid_configuration
            .item(&Value::from("fields"))?
            .item(&sorting)?
            .has_item(&Value::from("sortable"))?
        {
            continue;
        }
        php::assign(
            &mut grid_configuration,
            &[
                Some("fields".into()),
                Some(sorting.clone()),
                Some("sortable".into()),
            ],
            Value::from(true),
        )?;
    }
    Ok(grid_configuration)
}
