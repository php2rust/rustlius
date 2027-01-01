//! `ComponentWithFormTrait`.
//!
//! Upstream: symfony/ux-live-component/src/ComponentWithFormTrait.php

use php_class::prelude::*;

/// Adds the members of the trait.
pub fn component_with_form(class: Class) -> Class {
    class
        .property(r"private ?\Symfony\Component\Form\FormView $formView = null")
        .property(r"private ?\Symfony\Component\Form\FormInterface $form = null")
        .property("?string $formName = null")
        .property("array $formValues = []")
        .property("bool $isValidated = false")
        .property("array $validatedFields = []")
        .property("private bool $shouldAutoSubmitForm = true")
        .method(
            r"protected instantiateForm(): \Symfony\Component\Form\FormInterface",
            |_, _| {
                Err(php::abstract_method(
                    r"Symfony\UX\LiveComponent\ComponentWithFormTrait",
                    "instantiateForm",
                ))
            },
        )
        .method("initializeForm(array $data): array", initialize_form)
        .method("submitFormOnRender(): void", submit_form_on_render)
        .method(
            r"getFormView(): \Symfony\Component\Form\FormView",
            get_form_view,
        )
        .method("getFormName(): string", get_form_name)
        .method("private resetForm(bool $soft = false): void", reset_form)
        .method(
            "private submitForm(bool $validateAll = true): void",
            submit_form,
        )
        .method(
            r"private getForm(): \Symfony\Component\Form\FormInterface",
            get_form,
        )
        .method(
            "private useNameAttributesAsModelName(): void",
            use_name_attributes_as_model_name,
        )
        .method("private getDataModelValue(): ?string", get_data_model_value)
        .method(
            r"private extractFormValues(\Symfony\Component\Form\FormView $formView): array",
            extract_form_values,
        )
        .method(
            r"private static isFieldDisabled(\Symfony\Component\Form\FormView $view): bool",
            is_field_disabled,
        )
        .method(
            "private clearErrorsForNonValidatedFields(\
                 \\Symfony\\Component\\Form\\FormInterface $form, string $currentPath = ''): \
                 void",
            clear_errors_for_non_validated_fields,
        )
        .method(
            "private extractErrors(\
                 \\Symfony\\Component\\Form\\FormInterface $form, string $prefix): array",
            extract_errors,
        )
        .attribute(
            "$formView",
            "ExposeInTemplate",
            &[("name", "form".into()), ("getter", "getFormView".into())],
        )
        .attribute("$formName", "LiveProp", &[])
        .attribute(
            "$formValues",
            "LiveProp",
            &[
                ("writable", true.into()),
                ("fieldName", "getFormName()".into()),
            ],
        )
        .attribute("$isValidated", "LiveProp", &[("writable", true.into())])
        .attribute("$validatedFields", "LiveProp", &[("writable", true.into())])
        .attribute("initializeForm", "PostMount", &[])
        .attribute("submitFormOnRender", "PreReRender", &[])
}

/// `initializeForm()`.
fn initialize_form(this: &Value, args: &[Value]) -> Outcome {
    let mut data = args[0].clone();
    if php::array_key_exists(&[&Value::from("form"), &data])?.is_truthy() {
        this.set("formView", data.item(&Value::from("form"))?)?;
        this.call("useNameAttributesAsModelName", &[])?;
        php::unset(&mut data, &Value::from("form"))?;
        if this.get("formView")?.is_truthy()
            && call_static(
                r"Symfony\UX\LiveComponent\Util\LiveFormUtility",
                "doesFormContainAnyErrors",
                &[&this.get("formView")?],
            )?
            .is_truthy()
        {
            this.set("isValidated", Value::from(true))?;
            this.set("validatedFields", Value::from(PhpArray::new()))?;
        }
    }
    this.set(
        "formValues",
        this.call("extractFormValues", &[&this.call("getFormView", &[])?])?,
    )?;
    Ok(data)
}

/// `submitFormOnRender()`.
fn submit_form_on_render(this: &Value, _: &[Value]) -> Outcome {
    if this.get("shouldAutoSubmitForm")?.is_truthy() {
        this.call("submitForm", &[&this.get("isValidated")?])?;
    }
    Ok(Value::Null)
}

/// `getFormView()`.
fn get_form_view(this: &Value, _: &[Value]) -> Outcome {
    if this.get("formView")?.is_null() {
        this.set(
            "formView",
            this.call("getForm", &[])?.call("createView", &[])?,
        )?;
        this.call("useNameAttributesAsModelName", &[])?;
    }
    this.get("formView")
}

/// `getFormName()`.
fn get_form_name(this: &Value, _: &[Value]) -> Outcome {
    if this.get("formName")?.is_null() {
        this.set(
            "formName",
            this.call("getFormView", &[])?
                .get("vars")?
                .item(&Value::from("name"))?,
        )?;
    }
    this.get("formName")
}

/// `resetForm()`.
fn reset_form(this: &Value, args: &[Value]) -> Outcome {
    let soft = &args[0];
    this.set("shouldAutoSubmitForm", Value::from(false))?;
    this.set("form", Value::Null)?;
    this.set("formView", Value::Null)?;
    if !same(&Value::from(true), soft) {
        this.set(
            "formValues",
            this.call("extractFormValues", &[&this.call("getFormView", &[])?])?,
        )?;
    }
    Ok(Value::Null)
}

/// `submitForm()`.
fn submit_form(this: &Value, args: &[Value]) -> Outcome {
    let validate_all = &args[0];
    if !this.get("formView")?.is_null() {
        this.call("resetForm", &[&Value::from(true)])?;
    }
    if ops::less(
        &php::intval(&php::ini_get(&[&Value::from("max_input_vars")])?),
        &call_static(
            r"Symfony\UX\LiveComponent\Util\LiveFormUtility",
            "countValues",
            &[&this.get("formValues")?],
        )?,
    ) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&Value::from(
                "The form was sent more values than the \"max_input_vars\" PHP setting \
                 allows.",
            )],
        )?);
    }
    if ops::less(
        &Value::from(1000),
        &php::count(&[&this.get("validatedFields")?])?,
    ) {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
            &[&Value::from("Too many validated fields.")],
        )?);
    }
    for (_, validated_field) in this.get("validatedFields")?.pairs()? {
        if !php::is_string(&[&validated_field])?.is_truthy() {
            return Err(php::exception(
                r"Symfony\Component\HttpKernel\Exception\BadRequestHttpException",
                &[&Value::from("The validated fields must be strings.")],
            )?);
        }
    }
    let form = this.call("getForm", &[])?;
    form.call("submit", &[&this.get("formValues")?])?;
    this.set("shouldAutoSubmitForm", Value::from(false))?;
    if validate_all.is_truthy() {
        this.set("isValidated", Value::from(true))?;
        this.set("validatedFields", Value::from(PhpArray::new()))?;
    } else {
        this.call(
            "clearErrorsForNonValidatedFields",
            &[&form, &form.call("getName", &[])?],
        )?;
    }
    this.set(
        "formValues",
        this.call("extractFormValues", &[&this.call("getFormView", &[])?])?,
    )?;
    this.set(
        "validatedFields",
        call_static(
            r"Symfony\UX\LiveComponent\Util\LiveFormUtility",
            "removePathsNotInData",
            &[
                &match this.get("validatedFields")? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &Value::from(
                    php_array![php::key(&form.call("getName", &[])?)? => this.get("formValues")?],
                ),
            ],
        )?,
    )?;
    if !form.call("isValid", &[])?.is_truthy() {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\UnprocessableEntityHttpException",
            &[&php::sprintf(&[
                &Value::from("Form validation failed:\n%s"),
                &php::implode(&[
                    &Value::from("\n"),
                    &this.call("extractErrors", &[&form, &form.call("getName", &[])?])?,
                ])?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `getForm()`.
fn get_form(this: &Value, _: &[Value]) -> Outcome {
    if this.get("form")?.is_null() {
        this.set("form", this.call("instantiateForm", &[])?)?;
    }
    this.get("form")
}

/// `useNameAttributesAsModelName()`.
fn use_name_attributes_as_model_name(this: &Value, _: &[Value]) -> Outcome {
    let model_value = this.call("getDataModelValue", &[])?;
    let mut attributes = match this
        .call("getFormView", &[])?
        .get("vars")?
        .item(&Value::from("attr"))?
    {
        value if value.is_truthy() => value,
        _ => Value::from(PhpArray::new()),
    };
    if model_value.is_null() {
        php::unset(&mut attributes, &Value::from("data-model"))?;
    } else {
        php::assign(
            &mut attributes,
            &[Some("data-model".into())],
            model_value.clone(),
        )?;
    }
    this.call("getFormView", &[])?.assign_item(
        "vars",
        &[Some("attr".into())],
        attributes.clone(),
    )?;
    Ok(Value::Null)
}

/// `getDataModelValue()`.
fn get_data_model_value(_: &Value, _: &[Value]) -> Outcome {
    Ok("on(change)|*".into())
}

/// `extractFormValues()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn extract_form_values(this: &Value, args: &[Value]) -> Outcome {
    let form_view = &args[0];
    let mut choice;
    let mut values = Value::from(PhpArray::new());
    for (_, child) in form_view.get("children")?.pairs()? {
        let name = child.get("vars")?.item(&Value::from("name"))?;
        let is_compound = match child.get("vars")?.item(&Value::from("compound_data"))? {
            Value::Null => match child.get("vars")?.item(&Value::from("compound"))? {
                Value::Null => Value::from(false),
                value => value,
            },
            value => value,
        };
        if is_compound.is_truthy()
            && !(match child.get("vars")?.item(&Value::from("expanded"))? {
                Value::Null => Value::from(false),
                value => value,
            })
            .is_truthy()
        {
            php::assign(
                &mut values,
                &[Some(name.clone())],
                this.call("extractFormValues", &[&child])?,
            )?;
            continue;
        }
        if php::array_key_exists(&[&Value::from("checked"), &child.get("vars")?])?.is_truthy() {
            php::assign(
                &mut values,
                &[Some(name.clone())],
                if child
                    .get("vars")?
                    .item(&Value::from("checked"))?
                    .is_truthy()
                    && !this.call("isFieldDisabled", &[&child])?.is_truthy()
                {
                    child.get("vars")?.item(&Value::from("value"))?
                } else {
                    Value::Null
                },
            )?;
            continue;
        }
        if (match child.get("vars")?.item(&Value::from("expanded"))? {
            Value::Null => Value::from(false),
            value => value,
        })
        .is_truthy()
        {
            let mut disabled_values = Value::from(PhpArray::new());
            for (_, expanded_child) in child.get("children")?.pairs()? {
                if this
                    .call("isFieldDisabled", &[&expanded_child])?
                    .is_truthy()
                {
                    php::assign(
                        &mut disabled_values,
                        &[None],
                        expanded_child.get("vars")?.item(&Value::from("value"))?,
                    )?;
                }
            }
            let submitted_values = php::array_values(&[&php::array_diff(&[
                &php::to_array(&child.get("vars")?.item(&Value::from("value"))?)?,
                &disabled_values,
            ])?])?;
            php::assign(
                &mut values,
                &[Some(name.clone())],
                if child
                    .get("vars")?
                    .item(&Value::from("multiple"))?
                    .is_truthy()
                {
                    submitted_values.clone()
                } else {
                    match submitted_values.item(&Value::from(0))? {
                        Value::Null => "".into(),
                        value => value,
                    }
                },
            )?;
            continue;
        }
        if php::array_key_exists(&[&Value::from("choices"), &child.get("vars")?])?.is_truthy()
            && child
                .get("vars")?
                .item(&Value::from("choices"))?
                .is_truthy()
            && child
                .get("vars")?
                .item(&Value::from("required"))?
                .is_truthy()
            && !child
                .get("vars")?
                .item(&Value::from("disabled"))?
                .is_truthy()
            && same(
                &Value::from(""),
                &child.get("vars")?.item(&Value::from("value"))?,
            )
            && !php::array_diff_key(&[
                &php::array_flip(&[&Value::from(php_array![
                    "choices",
                    "expanded",
                    "multiple",
                    "placeholder",
                    "placeholder_in_choices",
                    "preferred_choices"
                ])])?,
                &child.get("vars")?,
            ])?
            .is_truthy()
            && !child
                .get("vars")?
                .item(&Value::from("expanded"))?
                .is_truthy()
            && !child
                .get("vars")?
                .item(&Value::from("multiple"))?
                .is_truthy()
            && !php::is_string(&[&child.get("vars")?.item(&Value::from("placeholder"))?])?
                .is_truthy()
            && !child
                .get("vars")?
                .item(&Value::from("placeholder"))?
                .is_a(r"Symfony\Contracts\Translation\TranslatableInterface")
        {
            let mut choices = match child.get("vars")?.item(&Value::from("preferred_choices"))? {
                value if value.is_truthy() => value,
                _ => child.get("vars")?.item(&Value::from("choices"))?,
            };
            loop {
                choice = choices.item(&php::array_key_first(&[&choices])?)?;
                if !choice.is_a(r"Symfony\Component\Form\ChoiceList\View\ChoiceGroupView") {
                    break;
                }

                if !(({
                    choices = choice.get("choices")?;
                    choices.clone()
                })
                .is_truthy())
                {
                    break;
                }
            }
            php::assign(
                &mut values,
                &[Some(name.clone())],
                match choice.clone() {
                    Value::Null => Value::Null,
                    object => object.get("value")?,
                },
            )?;
            continue;
        }
        php::assign(
            &mut values,
            &[Some(name.clone())],
            child.get("vars")?.item(&Value::from("value"))?,
        )?;
    }
    Ok(values)
}

/// `isFieldDisabled()`.
fn is_field_disabled(_: &Value, args: &[Value]) -> Outcome {
    let view = &args[0];
    Ok(Value::from(
        (match view.get("vars")?.item(&Value::from("disabled"))? {
            Value::Null => Value::from(false),
            value => value,
        })
        .is_truthy()
            || (match view
                .get("vars")?
                .item(&Value::from("attr"))?
                .item(&Value::from("disabled"))?
            {
                Value::Null => Value::from(false),
                value => value,
            })
            .is_truthy(),
    ))
}

/// `clearErrorsForNonValidatedFields()`.
fn clear_errors_for_non_validated_fields(this: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let current_path = &args[1];
    if form.is_a(r"Symfony\Component\Form\ClearableErrorsInterface")
        && (!current_path.is_truthy()
            || !php::in_array(&[
                current_path,
                &this.get("validatedFields")?,
                &Value::from(true),
            ])?
            .is_truthy())
    {
        form.call("clearErrors", &[])?;
    }
    for (name, child) in form.pairs()? {
        this.call(
            "clearErrorsForNonValidatedFields",
            &[
                &child,
                &php::sprintf(&[&Value::from("%s.%s"), current_path, &name])?,
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `extractErrors()`.
fn extract_errors(this: &Value, args: &[Value]) -> Outcome {
    let form = &args[0];
    let prefix = &args[1];
    let mut errors = Value::from(PhpArray::new());
    for (_, error) in form.call("getErrors", &[])?.pairs()? {
        php::assign(
            &mut errors,
            &[None],
            php::concat(&[prefix, &Value::from(": "), &error.call("getMessage", &[])?])?,
        )?;
    }
    let mut child_errors = Value::from(PhpArray::new());
    for (name, child) in form.call("all", &[])?.pairs()? {
        php::assign(
            &mut child_errors,
            &[None],
            this.call(
                "extractErrors",
                &[&child, &php::concat(&[prefix, &Value::from("."), &name])?],
            )?,
        )?;
    }
    let mut lists = vec![errors];
    lists.extend(php::values(&child_errors)?);
    php::array_merge(&lists.iter().collect::<Vec<_>>())
}
