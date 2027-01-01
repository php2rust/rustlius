//! `TwigRenderer`.
//!
//! Upstream: knplabs/knp-menu/src/Knp/Menu/Renderer/TwigRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Knp\Menu\Renderer\TwigRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Knp\Menu\Renderer\RendererInterface"])
        .import(&[
            r"Knp\Menu\ItemInterface",
            r"Knp\Menu\Matcher\MatcherInterface",
            r"Twig\Environment",
        ])
        .property("private Environment $environment")
        .property("private MatcherInterface $matcher")
        .property("private array $defaultOptions")
        .method(
            "__construct(\
                 Environment $environment, string $template, MatcherInterface $matcher, array \
                 $defaultOptions = [])",
            constructor,
        )
        .method(
            "render(ItemInterface $item, array $options = []): string",
            render,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("environment", args[0].clone())?;
    this.set("matcher", args[2].clone())?;
    this.set("defaultOptions", args[3].clone())?;
    let template = &args[1];
    let default_options = &args[3];
    this.set("defaultOptions", php::array_merge(&[&Value::from(php_array!["depth" => Value::Null, "matchingDepth" => Value::Null, "currentAsLink" => true, "currentClass" => "current", "ancestorClass" => "current_ancestor", "firstClass" => "first", "lastClass" => "last", "template" => template.clone(), "compressed" => false, "allow_safe_labels" => false, "clear_matcher" => true, "leaf_class" => Value::Null, "branch_class" => Value::Null]), default_options])?)?;
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let item = &args[0];
    let mut options = args[1].clone();
    options = php::array_merge(&[&this.get("defaultOptions")?, &options])?;
    let html = this.get("environment")?.call("render", &[&options.item(&Value::from("template"))?, &Value::from(php_array!["item" => item.clone(), "options" => options.clone(), "matcher" => this.get("matcher")?])])?;
    if options.item(&Value::from("clear_matcher"))?.is_truthy() {
        this.get("matcher")?.call("clear", &[])?;
    }
    Ok(html)
}
