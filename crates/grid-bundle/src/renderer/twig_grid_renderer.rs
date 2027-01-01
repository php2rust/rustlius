//! `TwigGridRenderer`.
//!
//! Upstream: sylius/grid-bundle/src/Bundle/Renderer/TwigGridRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\GridBundle\Renderer\TwigGridRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\Grid\Renderer\GridRendererInterface"])
        .import(&[
            r"Sylius\Bundle\GridBundle\Form\Registry\FormTypeRegistryInterface",
            r"Sylius\Bundle\GridBundle\Parser\OptionsParserInterface",
            r"Sylius\Component\Grid\Definition\Action",
            r"Sylius\Component\Grid\Definition\Field",
            r"Sylius\Component\Grid\Definition\Filter",
            r"Sylius\Component\Grid\View\GridViewInterface",
            r"Sylius\Component\Registry\ServiceRegistryInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Twig\Environment",
        ])
        .property("private readonly Environment $twig")
        .property("private readonly ServiceRegistryInterface $fieldsRegistry")
        .property("private readonly FormFactoryInterface $formFactory")
        .property("private readonly FormTypeRegistryInterface $formTypeRegistry")
        .property("private readonly string $defaultTemplate")
        .property("private readonly array $actionTemplates")
        .property("private readonly array $filterTemplates")
        .property("private readonly ?OptionsParserInterface $optionsParser")
        .method(
            "__construct(\
                 Environment $twig, ServiceRegistryInterface $fieldsRegistry, \
                 FormFactoryInterface $formFactory, FormTypeRegistryInterface \
                 $formTypeRegistry, string $defaultTemplate, array $actionTemplates = [], array \
                 $filterTemplates = [], ?OptionsParserInterface $optionsParser = null)",
            constructor,
        )
        .method(
            "render(GridViewInterface $gridView, ?string $template = null)",
            render,
        )
        .method(
            "renderField(GridViewInterface $gridView, Field $field, $data)",
            render_field,
        )
        .method(
            "renderAction(GridViewInterface $gridView, Action $action, $data = null)",
            render_action,
        )
        .method(
            "renderFilter(GridViewInterface $gridView, Filter $filter)",
            render_filter,
        )
        .method(
            "private getFilterTemplate(Filter $filter): string",
            get_filter_template,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("twig", args[0].clone())?;
    this.set("fieldsRegistry", args[1].clone())?;
    this.set("formFactory", args[2].clone())?;
    this.set("formTypeRegistry", args[3].clone())?;
    this.set("defaultTemplate", args[4].clone())?;
    this.set("actionTemplates", args[5].clone())?;
    this.set("filterTemplates", args[6].clone())?;
    this.set("optionsParser", args[7].clone())?;
    let options_parser = &args[7];
    if options_parser.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/grid-bundle"),
            &Value::from("1.14"),
            &Value::from(
                "Not passing an instance of \"%s\" as the eighth constructor argument of \
                 \"%s\" is deprecated.",
            ),
            &Value::from(r"Sylius\Bundle\GridBundle\Parser\OptionsParserInterface"),
            &Value::from(r"Sylius\Bundle\GridBundle\Renderer\TwigGridRenderer"),
        ])?;
    }
    Ok(Value::Null)
}

/// `render()`.
fn render(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let template = &args[1];
    this.get("twig")?.call(
        "render",
        &[
            &match template.clone() {
                value if value.is_truthy() => value,
                _ => this.get("defaultTemplate")?,
            },
            &Value::from(php_array!["grid" => grid_view.clone()]),
        ],
    )
}

/// `renderField()`.
fn render_field(this: &Value, args: &[Value]) -> Outcome {
    let field = &args[1];
    let data = &args[2];
    let field_type = this
        .get("fieldsRegistry")?
        .call("get", &[&field.call("getType", &[])?])?;
    let resolver = construct(r"Symfony\Component\OptionsResolver\OptionsResolver", &[])?;
    field_type.call("configureOptions", &[&resolver])?;
    let mut options = field.call("getOptions", &[])?;
    if !this.get("optionsParser")?.is_null() {
        options = this
            .get("optionsParser")?
            .call("parseOptions", &[&options])?;
    }
    options = resolver.call("resolve", &[&options])?;
    field_type.call("render", &[field, data, &options])
}

/// `renderAction()`.
fn render_action(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let action = &args[1];
    let data = &args[2];
    let type_ = action.call("getType", &[])?;
    let template = match action.call("getTemplate", &[])? {
        Value::Null => this.get("actionTemplates")?.item(&type_)?,
        value => value,
    };
    if template.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Missing template for action type \"%s\"."),
                &type_,
            ])?],
        )?);
    }
    this.get("twig")?.call("render", &[&template, &Value::from(php_array!["grid" => grid_view.clone(), "action" => action.clone(), "data" => data.clone()])])
}

/// `renderFilter()`.
fn render_filter(this: &Value, args: &[Value]) -> Outcome {
    let grid_view = &args[0];
    let filter = &args[1];
    let template = this.call("getFilterTemplate", &[filter])?;
    let form = this.get("formFactory")?.call("createNamed", &[&Value::from("criteria"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\FormType"), &Value::from(PhpArray::new()), &Value::from(php_array!["allow_extra_fields" => true, "csrf_protection" => false, "required" => false])])?;
    form.call(
        "add",
        &[
            &filter.call("getName", &[])?,
            &this.get("formTypeRegistry")?.call(
                "get",
                &[&filter.call("getType", &[])?, &Value::from("default")],
            )?,
            &filter.call("getFormOptions", &[])?,
        ],
    )?;
    let criteria = grid_view.call("getParameters", &[])?.call(
        "get",
        &[&Value::from("criteria"), &Value::from(PhpArray::new())],
    )?;
    form.call("submit", &[&criteria])?;
    this.get("twig")?.call("render", &[&template, &Value::from(php_array!["grid" => grid_view.clone(), "filter" => filter.clone(), "form" => form.call("get", &[&filter.call("getName", &[])?])?.call("createView", &[])?])])
}

/// `getFilterTemplate()`.
fn get_filter_template(this: &Value, args: &[Value]) -> Outcome {
    let filter = &args[0];
    let template = filter.call("getTemplate", &[])?;
    if !template.is_null() {
        return Ok(template);
    }
    let type_ = filter.call("getType", &[])?;
    if !this.get("filterTemplates")?.has_item(&type_)? {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Missing template for filter type \"%s\"."),
                &type_,
            ])?],
        )?);
    }
    this.get("filterTemplates")?.item(&type_)
}
