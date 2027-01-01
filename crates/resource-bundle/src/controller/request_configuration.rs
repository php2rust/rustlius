//! `RequestConfiguration`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/RequestConfiguration.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\RequestConfiguration";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private Request $request")
        .property("private MetadataInterface $metadata")
        .property("private Parameters $parameters")
        .method(
            "__construct(MetadataInterface $metadata, Request $request, Parameters $parameters)",
            constructor,
        )
        .getter("getRequest()", "request")
        .getter("getMetadata()", "metadata")
        .getter("getParameters()", "parameters")
        .method("getSection()", get_section)
        .method("isHtmlRequest()", is_html_request)
        .method("getDefaultTemplate($name)", get_default_template)
        .method("getTemplate($name)", get_template)
        .method("getFormType()", get_form_type)
        .method("getFormOptions()", get_form_options)
        .method("getRouteName($name)", get_route_name)
        .method("getRedirectRoute($name)", get_redirect_route)
        .method("getRedirectHash()", get_redirect_hash)
        .method("getRedirectReferer()", get_redirect_referer)
        .method(
            "getRedirectParameters($resource = null)",
            get_redirect_parameters,
        )
        .method(
            "private addExtraRedirectParameters($parameters): array",
            add_extra_redirect_parameters,
        )
        .method("isLimited()", is_limited)
        .method("getLimit()", get_limit)
        .method("isPaginated()", is_paginated)
        .method("getPaginationMaxPerPage()", get_pagination_max_per_page)
        .method("isFilterable()", is_filterable)
        .method("getCriteria(array $criteria = [])", get_criteria)
        .method("isSortable()", is_sortable)
        .method("getSorting(array $sorting = [])", get_sorting)
        .method(
            "getRequestParameter($parameter, $defaults = [])",
            get_request_parameter,
        )
        .method("getRepositoryMethod()", get_repository_method)
        .method("getRepositoryArguments()", get_repository_arguments)
        .method("getFactoryMethod()", get_factory_method)
        .method("getFactoryArguments()", get_factory_arguments)
        .method("getFlashMessage($message)", get_flash_message)
        .method("getSortablePosition()", get_sortable_position)
        .method("getSerializationGroups()", get_serialization_groups)
        .method("getSerializationVersion()", get_serialization_version)
        .method("getEvent()", get_event)
        .method("hasPermission()", has_permission)
        .method("getPermission($name)", get_permission)
        .method("isHeaderRedirection()", is_header_redirection)
        .method("getVars()", get_vars)
        .method(
            "private parseResourceValues(array $parameters, $resource): array",
            parse_resource_values,
        )
        .method("hasGrid()", has_grid)
        .method("getGrid()", get_grid)
        .method("hasStateMachine()", has_state_machine)
        .method("getStateMachineGraph()", get_state_machine_graph)
        .method("getStateMachineTransition()", get_state_machine_transition)
        .method("isCsrfProtectionEnabled()", is_csrf_protection_enabled)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let request = &args[1];
    let parameters = &args[2];
    this.set("metadata", metadata.clone())?;
    this.set("request", request.clone())?;
    this.set("parameters", parameters.clone())?;
    Ok(Value::Null)
}

/// `getSection()`.
fn get_section(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?
        .call("get", &[&Value::from("section")])
}

/// `isHtmlRequest()`.
fn is_html_request(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(same(
        &Value::from("html"),
        &this.get("request")?.call("getRequestFormat", &[])?,
    )))
}

/// `getDefaultTemplate()`.
fn get_default_template(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let templates_namespace =
        php::strval(&this.get("metadata")?.call("getTemplatesNamespace", &[])?)?;
    if !same(
        &Value::from(false),
        &php::strpos(&[&templates_namespace, &Value::from(":")])?,
    ) {
        return php::sprintf(&[
            &Value::from("%s:%s.%s"),
            &templates_namespace,
            name,
            &Value::from("twig"),
        ]);
    }
    php::sprintf(&[
        &Value::from("%s/%s.%s"),
        &templates_namespace,
        name,
        &Value::from("twig"),
    ])
}

/// `getTemplate()`.
fn get_template(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let template = this.get("parameters")?.call(
        "get",
        &[
            &Value::from("template"),
            &this.call("getDefaultTemplate", &[name])?,
        ],
    )?;
    if template.is_null() {
        return Err(php::exception(
            "RuntimeException",
            &[&php::sprintf(&[
                &Value::from("Could not resolve template for resource \"%s\"."),
                &this.get("metadata")?.call("getAlias", &[])?,
            ])?],
        )?);
    }
    Ok(template)
}

/// `getFormType()`.
fn get_form_type(this: &Value, _: &[Value]) -> Outcome {
    let form = this
        .get("parameters")?
        .call("get", &[&Value::from("form")])?;
    if form.has_item(&Value::from("type"))? {
        return form.item(&Value::from("type"));
    }
    if php::is_string(&[&form])?.is_truthy() {
        return Ok(form);
    }
    this.get("metadata")?
        .call("getClass", &[&Value::from("form")])
}

/// `getFormOptions()`.
fn get_form_options(this: &Value, _: &[Value]) -> Outcome {
    let form = this
        .get("parameters")?
        .call("get", &[&Value::from("form")])?;
    if form.has_item(&Value::from("options"))? {
        return form.item(&Value::from("options"));
    }
    Ok(Value::from(PhpArray::new()))
}

/// `getRouteName()`.
fn get_route_name(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let section = this.call("getSection", &[])?;
    let section_prefix = if section.is_truthy() {
        php::concat(&[&section, &Value::from("_")])?
    } else {
        "".into()
    };
    php::sprintf(&[
        &Value::from("%s_%s%s_%s"),
        &this.get("metadata")?.call("getApplicationName", &[])?,
        &section_prefix,
        &this.get("metadata")?.call("getName", &[])?,
        name,
    ])
}

/// `getRedirectRoute()`.
fn get_redirect_route(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let redirect = this
        .get("parameters")?
        .call("get", &[&Value::from("redirect")])?;
    if redirect.is_null() {
        return this.call("getRouteName", &[name]);
    }
    if php::is_array(&[&redirect])?.is_truthy() {
        if redirect.item(&Value::from("referer"))?.is_truthy() {
            return Ok("referer".into());
        }
        return redirect.item(&Value::from("route"));
    }
    Ok(redirect)
}

/// `getRedirectHash()`.
fn get_redirect_hash(this: &Value, _: &[Value]) -> Outcome {
    let redirect = this
        .get("parameters")?
        .call("get", &[&Value::from("redirect")])?;
    if !php::is_array(&[&redirect])?.is_truthy()
        || !redirect.item(&Value::from("hash"))?.is_truthy()
    {
        return Ok("".into());
    }
    php::concat(&[&Value::from("#"), &redirect.item(&Value::from("hash"))?])
}

/// `getRedirectReferer()`.
fn get_redirect_referer(this: &Value, _: &[Value]) -> Outcome {
    let redirect = this
        .get("parameters")?
        .call("get", &[&Value::from("redirect")])?;
    let referer = this
        .get("request")?
        .get("headers")?
        .call("get", &[&Value::from("referer")])?;
    if !php::is_array(&[&redirect])?.is_truthy()
        || !redirect.item(&Value::from("referer"))?.is_truthy()
    {
        return Ok(referer);
    }
    if same(&redirect.item(&Value::from("referer"))?, &Value::from(true)) {
        return Ok(referer);
    }
    redirect.item(&Value::from("referer"))
}

/// `getRedirectParameters()`.
fn get_redirect_parameters(this: &Value, args: &[Value]) -> Outcome {
    let resource = &args[0];
    let mut redirect = this
        .get("parameters")?
        .call("get", &[&Value::from("redirect")])?;
    if redirect.has_item(&Value::from("parameters"))?
        && same(
            &redirect.item(&Value::from("parameters"))?,
            &Value::from(PhpArray::new()),
        )
    {
        return Ok(Value::from(PhpArray::new()));
    }
    if !php::is_array(&[&redirect])?.is_truthy() {
        redirect = Value::from(php_array!["parameters" => Value::from(PhpArray::new())]);
    }
    let mut parameters = match redirect.item(&Value::from("parameters"))? {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    parameters = this.call("addExtraRedirectParameters", &[&parameters])?;
    if !resource.is_null() {
        parameters = this.call("parseResourceValues", &[&parameters, resource])?;
    }
    Ok(parameters)
}

/// `addExtraRedirectParameters()`.
fn add_extra_redirect_parameters(this: &Value, args: &[Value]) -> Outcome {
    let mut parameters = args[0].clone();
    let vars = this.call("getVars", &[])?;
    let accessor = call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?;
    if accessor
        .call(
            "isReadable",
            &[&vars, &Value::from("[redirect][parameters]")],
        )?
        .is_truthy()
    {
        let extra_parameters =
            accessor.call("getValue", &[&vars, &Value::from("[redirect][parameters]")])?;
        if php::is_array(&[&extra_parameters])?.is_truthy() {
            parameters = php::array_merge(&[&parameters, &extra_parameters])?;
        }
    }
    Ok(parameters)
}

/// `isLimited()`.
fn is_limited(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        this.get("parameters")?
            .call("get", &[&Value::from("limit"), &Value::from(false)])?
            .is_truthy(),
    ))
}

/// `getLimit()`.
#[expect(clippy::useless_let_if_seq, reason = "the same steps as in PHP")]
fn get_limit(this: &Value, _: &[Value]) -> Outcome {
    let mut limit = Value::Null;
    if this.call("isLimited", &[])?.is_truthy() {
        limit = php::intval(
            &this
                .get("parameters")?
                .call("get", &[&Value::from("limit"), &Value::from(10)])?,
        );
    }
    Ok(limit)
}

/// `isPaginated()`.
fn is_paginated(this: &Value, _: &[Value]) -> Outcome {
    let pagination = this
        .get("parameters")?
        .call("get", &[&Value::from("paginate"), &Value::from(true)])?;
    Ok(Value::from(
        !same(&pagination, &Value::from(false)) && !pagination.is_null(),
    ))
}

/// `getPaginationMaxPerPage()`.
fn get_pagination_max_per_page(this: &Value, _: &[Value]) -> Outcome {
    Ok(php::intval(&this.get("parameters")?.call(
        "get",
        &[&Value::from("paginate"), &Value::from(10)],
    )?))
}

/// `isFilterable()`.
fn is_filterable(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        this.get("parameters")?
            .call("get", &[&Value::from("filterable"), &Value::from(false)])?
            .is_truthy(),
    ))
}

/// `getCriteria()`.
fn get_criteria(this: &Value, args: &[Value]) -> Outcome {
    let criteria = &args[0];
    let default_criteria = php::array_merge(&[
        &this.get("parameters")?.call(
            "get",
            &[&Value::from("criteria"), &Value::from(PhpArray::new())],
        )?,
        criteria,
    ])?;
    if this.call("isFilterable", &[])?.is_truthy() {
        return this.call(
            "getRequestParameter",
            &[&Value::from("criteria"), &default_criteria],
        );
    }
    Ok(default_criteria)
}

/// `isSortable()`.
fn is_sortable(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        this.get("parameters")?
            .call("get", &[&Value::from("sortable"), &Value::from(false)])?
            .is_truthy(),
    ))
}

/// `getSorting()`.
fn get_sorting(this: &Value, args: &[Value]) -> Outcome {
    let mut sorting = args[0].clone();
    let default_sorting = php::array_merge(&[
        &this.get("parameters")?.call(
            "get",
            &[&Value::from("sorting"), &Value::from(PhpArray::new())],
        )?,
        &sorting,
    ])?;
    if this.call("isSortable", &[])?.is_truthy() {
        sorting = this.call("getRequestParameter", &[&Value::from("sorting")])?;
        for (key, value) in default_sorting.pairs()? {
            if !sorting.has_item(&key)? {
                php::assign(&mut sorting, &[Some(key.clone())], value.clone())?;
            }
        }
        return Ok(sorting);
    }
    Ok(default_sorting)
}

/// `getRequestParameter()`.
fn get_request_parameter(this: &Value, args: &[Value]) -> Outcome {
    let parameter = &args[0];
    let defaults = &args[1];
    php::array_replace_recursive(&[
        defaults,
        &call_static(
            r"Sylius\Bundle\ResourceBundle\Provider\RequestParameterProvider",
            "provide",
            &[
                &this.get("request")?,
                parameter,
                &Value::from(PhpArray::new()),
            ],
        )?,
    ])
}

/// `getRepositoryMethod()`.
fn get_repository_method(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("parameters")?
        .call("has", &[&Value::from("repository")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let repository = this
        .get("parameters")?
        .call("get", &[&Value::from("repository")])?;
    Ok(if php::is_array(&[&repository])?.is_truthy() {
        repository.item(&Value::from("method"))?
    } else {
        repository.clone()
    })
}

/// `getRepositoryArguments()`.
fn get_repository_arguments(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("parameters")?
        .call("has", &[&Value::from("repository")])?
        .is_truthy()
    {
        return Ok(Value::from(PhpArray::new()));
    }
    let repository = this
        .get("parameters")?
        .call("get", &[&Value::from("repository")])?;
    if !repository.has_item(&Value::from("arguments"))? {
        return Ok(Value::from(PhpArray::new()));
    }
    Ok(
        if php::is_array(&[&repository.item(&Value::from("arguments"))?])?.is_truthy() {
            repository.item(&Value::from("arguments"))?
        } else {
            Value::from(php_array![repository.item(&Value::from("arguments"))?])
        },
    )
}

/// `getFactoryMethod()`.
fn get_factory_method(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("parameters")?
        .call("has", &[&Value::from("factory")])?
        .is_truthy()
    {
        return Ok(Value::Null);
    }
    let factory = this
        .get("parameters")?
        .call("get", &[&Value::from("factory")])?;
    Ok(if php::is_array(&[&factory])?.is_truthy() {
        factory.item(&Value::from("method"))?
    } else {
        factory.clone()
    })
}

/// `getFactoryArguments()`.
fn get_factory_arguments(this: &Value, _: &[Value]) -> Outcome {
    if !this
        .get("parameters")?
        .call("has", &[&Value::from("factory")])?
        .is_truthy()
    {
        return Ok(Value::from(PhpArray::new()));
    }
    let factory = this
        .get("parameters")?
        .call("get", &[&Value::from("factory")])?;
    if !factory.has_item(&Value::from("arguments"))? {
        return Ok(Value::from(PhpArray::new()));
    }
    Ok(
        if php::is_array(&[&factory.item(&Value::from("arguments"))?])?.is_truthy() {
            factory.item(&Value::from("arguments"))?
        } else {
            Value::from(php_array![factory.item(&Value::from("arguments"))?])
        },
    )
}

/// `getFlashMessage()`.
fn get_flash_message(this: &Value, args: &[Value]) -> Outcome {
    let message = &args[0];
    this.get("parameters")?.call(
        "get",
        &[
            &Value::from("flash"),
            &php::sprintf(&[
                &Value::from("%s.%s.%s"),
                &this.get("metadata")?.call("getApplicationName", &[])?,
                &this.get("metadata")?.call("getName", &[])?,
                message,
            ])?,
        ],
    )
}

/// `getSortablePosition()`.
fn get_sortable_position(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?.call(
        "get",
        &[&Value::from("sortable_position"), &Value::from("position")],
    )
}

/// `getSerializationGroups()`.
fn get_serialization_groups(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?.call(
        "get",
        &[
            &Value::from("serialization_groups"),
            &Value::from(PhpArray::new()),
        ],
    )
}

/// `getSerializationVersion()`.
fn get_serialization_version(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?
        .call("get", &[&Value::from("serialization_version")])
}

/// `getEvent()`.
fn get_event(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?
        .call("get", &[&Value::from("event")])
}

/// `hasPermission()`.
fn has_permission(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(!same(
        &Value::from(false),
        &this
            .get("parameters")?
            .call("get", &[&Value::from("permission"), &Value::from(false)])?,
    )))
}

/// `getPermission()`.
fn get_permission(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let permission = this
        .get("parameters")?
        .call("get", &[&Value::from("permission")])?;
    if permission.is_null() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from(
                "Current action does not require any authorization.",
            )],
        )?);
    }
    if same(&Value::from(true), &permission) {
        return php::sprintf(&[
            &Value::from("%s.%s.%s"),
            &this.get("metadata")?.call("getApplicationName", &[])?,
            &this.get("metadata")?.call("getName", &[])?,
            name,
        ]);
    }
    Ok(permission)
}

/// `isHeaderRedirection()`.
fn is_header_redirection(this: &Value, _: &[Value]) -> Outcome {
    let redirect = this
        .get("parameters")?
        .call("get", &[&Value::from("redirect")])?;
    if !php::is_array(&[&redirect])?.is_truthy() || !redirect.has_item(&Value::from("header"))? {
        return Ok(Value::from(false));
    }
    if same(&Value::from("xhr"), &redirect.item(&Value::from("header"))?) {
        return this.call("getRequest", &[])?.call("isXmlHttpRequest", &[]);
    }
    Ok(Value::from(
        redirect.item(&Value::from("header"))?.is_truthy(),
    ))
}

/// `getVars()`.
fn get_vars(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?.call(
        "get",
        &[&Value::from("vars"), &Value::from(PhpArray::new())],
    )
}

/// `parseResourceValues()`.
fn parse_resource_values(this: &Value, args: &[Value]) -> Outcome {
    let mut parameters = args[0].clone();
    let resource = &args[1];
    let accessor = call_static(
        r"Symfony\Component\PropertyAccess\PropertyAccess",
        "createPropertyAccessor",
        &[],
    )?;
    if !parameters.is_truthy() {
        return Ok(Value::from(
            php_array!["id" => accessor.call("getValue", &[resource, &Value::from("id")])?],
        ));
    }
    for (key, value) in parameters.pairs()? {
        if php::is_array(&[&value])?.is_truthy() {
            php::assign(
                &mut parameters,
                &[Some(key.clone())],
                this.call("parseResourceValues", &[&value, resource])?,
            )?;
        }
        if php::is_string(&[&value])?.is_truthy()
            && same(
                &Value::from(0),
                &php::strpos(&[&value, &Value::from("resource.")])?,
            )
        {
            php::assign(
                &mut parameters,
                &[Some(key.clone())],
                accessor.call(
                    "getValue",
                    &[resource, &php::substr(&[&value, &Value::from(9)])?],
                )?,
            )?;
        }
    }
    Ok(parameters)
}

/// `hasGrid()`.
fn has_grid(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?.call("has", &[&Value::from("grid")])
}

/// `getGrid()`.
fn get_grid(this: &Value, _: &[Value]) -> Outcome {
    if !this.call("hasGrid", &[])?.is_truthy() {
        return Err(php::exception(
            "LogicException",
            &[&Value::from("Current action does not use grid.")],
        )?);
    }
    this.get("parameters")?.call("get", &[&Value::from("grid")])
}

/// `hasStateMachine()`.
fn has_state_machine(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?
        .call("has", &[&Value::from("state_machine")])
}

/// `getStateMachineGraph()`.
fn get_state_machine_graph(this: &Value, _: &[Value]) -> Outcome {
    let options = this
        .get("parameters")?
        .call("get", &[&Value::from("state_machine")])?;
    options.item(&Value::from("graph"))
}

/// `getStateMachineTransition()`.
fn get_state_machine_transition(this: &Value, _: &[Value]) -> Outcome {
    let options = this
        .get("parameters")?
        .call("get", &[&Value::from("state_machine")])?;
    options.item(&Value::from("transition"))
}

/// `isCsrfProtectionEnabled()`.
fn is_csrf_protection_enabled(this: &Value, _: &[Value]) -> Outcome {
    this.get("parameters")?.call(
        "get",
        &[&Value::from("csrf_protection"), &Value::from(true)],
    )
}
