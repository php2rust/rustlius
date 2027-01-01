//! `HookRenderer`.
//!
//! Upstream: sylius/twig-hooks/src/Hook/Renderer/HookRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigHooks\Hook\Renderer\HookRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\TwigHooks\Hook\Renderer\HookRendererInterface"])
        .import(&[
            r"Sylius\TwigHooks\Hookable\Checker\HookableConditionCheckerInterface",
            r"Sylius\TwigHooks\Hookable\Metadata\HookableMetadataFactoryInterface",
            r"Sylius\TwigHooks\Hookable\Renderer\HookableRendererInterface",
            r"Sylius\TwigHooks\Provider\ConfigurationProviderInterface",
            r"Sylius\TwigHooks\Provider\ContextProviderInterface",
            r"Sylius\TwigHooks\Registry\HookablesRegistry",
        ])
        .property("private readonly HookablesRegistry $hookablesRegistry")
        .property("private readonly HookableRendererInterface $compositeHookableRenderer")
        .property("private readonly ContextProviderInterface $contextProvider")
        .property("private readonly ConfigurationProviderInterface $configurationProvider")
        .property("private readonly HookableMetadataFactoryInterface $hookableMetadataFactory")
        .property("private readonly HookableConditionCheckerInterface $hookableConditionChecker")
        .method(
            "__construct(\
                 HookablesRegistry $hookablesRegistry, HookableRendererInterface \
                 $compositeHookableRenderer, ContextProviderInterface $contextProvider, \
                 ConfigurationProviderInterface $configurationProvider, \
                 HookableMetadataFactoryInterface $hookableMetadataFactory, \
                 HookableConditionCheckerInterface $hookableConditionChecker)",
            constructor,
        )
        .method(
            "render(array $hookNames, array $hookContext = []): string",
            render,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("hookablesRegistry", args[0].clone())?;
    this.set("compositeHookableRenderer", args[1].clone())?;
    this.set("contextProvider", args[2].clone())?;
    this.set("configurationProvider", args[3].clone())?;
    this.set("hookableMetadataFactory", args[4].clone())?;
    this.set("hookableConditionChecker", args[5].clone())?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let hook_names = &args[0];
    let hook_context = &args[1];
    let hookables = this
        .get("hookablesRegistry")?
        .call("getEnabledFor", &[hook_names])?;
    let mut rendered_hookables = Value::from(PhpArray::new());
    for (_, hookable) in hookables.pairs()? {
        let hook_metadata = construct(
            r"Sylius\TwigHooks\Hook\Metadata\HookMetadata",
            &[
                &hookable.get("hookName")?,
                &construct(r"Sylius\TwigHooks\Bag\DataBag", &[hook_context])?,
            ],
        )?;
        let context = this
            .get("contextProvider")?
            .call("provide", &[&hookable, hook_context])?;
        if !this
            .get("hookableConditionChecker")?
            .call("isEnabled", &[&hookable, &context])?
            .is_truthy()
        {
            continue;
        }
        let configuration = this
            .get("configurationProvider")?
            .call("provide", &[&hookable])?;
        let hookable_metadata = this.get("hookableMetadataFactory")?.call(
            "create",
            &[
                &hook_metadata,
                &construct(r"Sylius\TwigHooks\Bag\DataBag", &[&context])?,
                &construct(r"Sylius\TwigHooks\Bag\ScalarDataBag", &[&configuration])?,
                hook_names,
            ],
        )?;
        php::assign(
            &mut rendered_hookables,
            &[None],
            this.get("compositeHookableRenderer")?
                .call("render", &[&hookable, &hookable_metadata])?,
        )?;
    }
    php::implode(&[&Value::from("\n"), &rendered_hookables])
}
