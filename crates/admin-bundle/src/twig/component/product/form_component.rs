//! `FormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Twig/Component/Product/FormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Twig\Component\Product\FormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_tools::component_tools)
        .uses(ui_bundle::twig::component::live_collection::live_collection)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .uses(ui_bundle::twig::component::resource_form_component::resource_form_component)
        .import(&[
            r"Sylius\Component\Product\Factory\ProductFactoryInterface",
            r"Sylius\Component\Product\Generator\SlugGeneratorInterface",
            r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface",
            r"Sylius\Resource\Model\ResourceInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("array $attributesToBeAdded = []")
        .property("bool $isSimple = false")
        .property("protected readonly SlugGeneratorInterface $slugGenerator")
        .property("protected readonly RepositoryInterface $productAttributeRepository")
        .property("protected readonly ProductFactoryInterface $productFactory")
        .method(
            "__construct(\
                 RepositoryInterface $productRepository, FormFactoryInterface $formFactory, \
                 string $resourceClass, string $formClass, SlugGeneratorInterface \
                 $slugGenerator, RepositoryInterface $productAttributeRepository, \
                 ProductFactoryInterface $productFactory)",
            constructor,
        )
        .method(
            "getMappedProductAttributes(): array",
            get_mapped_product_attributes,
        )
        .method(
            "applyToAll(string $attributeCode, string $localeCode): void",
            apply_to_all,
        )
        .method(
            "removeAttribute(string $attributeCode): void",
            remove_attribute,
        )
        .method("addAttributes(): void", add_attributes)
        .method(
            "generateProductSlug(string $localeCode): void",
            generate_product_slug,
        )
        .method(
            "hydrateAttributesToBeAdded(string $value): array",
            hydrate_attributes_to_be_added,
        )
        .method(
            "dehydrateAttributesToBeAdded(array $value): string",
            dehydrate_attributes_to_be_added,
        )
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .method(
            "protected createResource(): ResourceInterface",
            create_resource,
        )
        .method(
            "protected getDataModelValue(): string",
            get_data_model_value,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute(
            "$attributesToBeAdded",
            "LiveProp",
            &[
                ("writable", true.into()),
                ("hydrateWith", "hydrateAttributesToBeAdded".into()),
                ("dehydrateWith", "dehydrateAttributesToBeAdded".into()),
            ],
        )
        .attribute(
            "$attributesToBeAdded",
            "ExposeInTemplate",
            &[("name", "attributes_to_be_added".into())],
        )
        .attribute("$isSimple", "LiveProp", &[("writable", false.into())])
        .attribute(
            "getMappedProductAttributes",
            "ExposeInTemplate",
            &[("name", "mapped_product_attributes".into())],
        )
        .attribute("applyToAll", "LiveAction", &[])
        .attribute("applyToAll($attributeCode)", "LiveArg", &[])
        .attribute("applyToAll($localeCode)", "LiveArg", &[])
        .attribute("removeAttribute", "LiveAction", &[])
        .attribute("removeAttribute($attributeCode)", "LiveArg", &[])
        .attribute("addAttributes", "LiveAction", &[])
        .attribute("generateProductSlug", "LiveAction", &[])
        .attribute("generateProductSlug($localeCode)", "LiveArg", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("slugGenerator", args[4].clone())?;
    this.set("productAttributeRepository", args[5].clone())?;
    this.set("productFactory", args[6].clone())?;
    let product_repository = &args[0];
    let form_factory = &args[1];
    let resource_class = &args[2];
    let form_class = &args[3];
    this.call(
        "initialize",
        &[product_repository, form_factory, resource_class, form_class],
    )?;
    Ok(Value::Null)
}

/// `getMappedProductAttributes()`.
fn get_mapped_product_attributes(this: &Value, _: &[Value]) -> Outcome {
    let mut mapped_attributes = Value::from(PhpArray::new());
    let attributes = this
        .call("getFormView", &[])?
        .get("children")?
        .item(&Value::from("attributes"))?;
    for (_, attribute) in attributes.get("children")?.pairs()? {
        let product_attribute_value = attribute.get("vars")?.item(&Value::from("value"))?;
        php::assign(
            &mut mapped_attributes,
            &[
                Some(
                    product_attribute_value
                        .call("getAttribute", &[])?
                        .call("getCode", &[])?,
                ),
                Some(product_attribute_value.call("getLocaleCode", &[])?),
            ],
            attribute.clone(),
        )?;
    }
    Ok(mapped_attributes)
}

/// `applyToAll()`.
fn apply_to_all(this: &Value, args: &[Value]) -> Outcome {
    let attribute_code = &args[0];
    let locale_code = &args[1];
    let mut matching_attributes = php::array_filter(&[
        &this.get("formValues")?.item(&Value::from("attributes"))?,
        &{
            let attribute_code = attribute_code.clone();
            let locale_code = locale_code.clone();
            php::closure(move |args| {
                let value = &args[0];
                Ok(Value::from(
                    same(&value.item(&Value::from("attribute"))?, &attribute_code)
                        && same(&value.item(&Value::from("localeCode"))?, &locale_code),
                ))
            })
        },
    ])?;
    let current_value =
        php::array_pop(&mut matching_attributes, &[])?.item(&Value::from("value"))?;
    this.assign_item("formValues", &[Some("attributes".into())], php::array_map(&[&{ let attribute_code = attribute_code.clone(); let current_value = current_value.clone(); php::closure(move |args| { let value = &args[0];
Ok(if same(&value.item(&Value::from("attribute"))?, &attribute_code) { Value::from(php_array!["attribute" => attribute_code.clone(), "localeCode" => value.item(&Value::from("localeCode"))?, "value" => current_value.clone()]) } else { value.clone() })
 }) }, &this.get("formValues")?.item(&Value::from("attributes"))?])?)?;
    Ok(Value::Null)
}

/// `removeAttribute()`.
fn remove_attribute(this: &Value, args: &[Value]) -> Outcome {
    let attribute_code = &args[0];
    this.assign_item(
        "formValues",
        &[Some("attributes".into())],
        php::array_filter(&[
            &this.get("formValues")?.item(&Value::from("attributes"))?,
            &{
                let attribute_code = attribute_code.clone();
                php::closure(move |args| {
                    let value = &args[0];
                    Ok(Value::from(!same(
                        &value.item(&Value::from("attribute"))?,
                        &attribute_code,
                    )))
                })
            },
        ])?,
    )?;
    this.call(
        "dispatchBrowserEvent",
        &[
            &Value::from("sylius_admin:product:form:attributed_deleted"),
            &Value::from(php_array!["attributeCode" => attribute_code.clone()]),
        ],
    )?;
    Ok(Value::Null)
}

/// `addAttributes()`.
fn add_attributes(this: &Value, _: &[Value]) -> Outcome {
    for (_, attribute_code) in this.get("attributesToBeAdded")?.pairs()? {
        let product_attribute = this
            .get("productAttributeRepository")?
            .call("find", &[&attribute_code])?;
        if !product_attribute.call("isTranslatable", &[])?.is_truthy() {
            this.assign_item("formValues", &[Some("attributes".into()), None], Value::from(php_array!["attribute" => product_attribute.call("getCode", &[])?, "localeCode" => Value::Null, "value" => ""]))?;
            continue;
        }
        for (locales_code, _) in this
            .get("formValues")?
            .item(&Value::from("translations"))?
            .pairs()?
        {
            this.assign_item("formValues", &[Some("attributes".into()), None], Value::from(php_array!["attribute" => product_attribute.call("getCode", &[])?, "localeCode" => locales_code.clone(), "value" => ""]))?;
        }
    }
    this.call(
        "dispatchBrowserEvent",
        &[&Value::from(
            "sylius_admin.product_attribute_autocomplete.clear_requested",
        )],
    )?;
    Ok(Value::Null)
}

/// `generateProductSlug()`.
fn generate_product_slug(this: &Value, args: &[Value]) -> Outcome {
    let locale_code = &args[0];
    this.assign_item(
        "formValues",
        &[
            Some("translations".into()),
            Some(locale_code.clone()),
            Some("slug".into()),
        ],
        this.get("slugGenerator")?.call(
            "generate",
            &[&this
                .get("formValues")?
                .item(&Value::from("translations"))?
                .item(locale_code)?
                .item(&Value::from("name"))?],
        )?,
    )?;
    Ok(Value::Null)
}

/// `hydrateAttributesToBeAdded()`.
fn hydrate_attributes_to_be_added(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    if same(&Value::from(""), value) {
        return Ok(Value::from(PhpArray::new()));
    }
    php::explode(&[&Value::from(","), value])
}

/// `dehydrateAttributesToBeAdded()`.
fn dehydrate_attributes_to_be_added(_: &Value, args: &[Value]) -> Outcome {
    let value = &args[0];
    php::implode(&[&Value::from(","), value])
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?
        .call("create", &[&this.get("formClass")?, &this.get("resource")?])
}

/// `createResource()`.
fn create_resource(this: &Value, _: &[Value]) -> Outcome {
    Ok(if this.get("isSimple")?.is_truthy() {
        this.get("productFactory")?.call("createWithVariant", &[])?
    } else {
        this.get("productFactory")?.call("createNew", &[])?
    })
}

/// `getDataModelValue()`.
fn get_data_model_value(_: &Value, _: &[Value]) -> Outcome {
    Ok("norender|*".into())
}
