//! `RequestConfigurationFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Controller/RequestConfigurationFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Controller\RequestConfigurationFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ResourceBundle\Controller\RequestConfigurationFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Symfony\Component\HttpFoundation\Request",
        ])
        .property("private ParametersParserInterface $parametersParser")
        .property("private $configurationClass")
        .property("private array $defaultParameters")
        .method(
            "__construct(\
                 ParametersParserInterface $parametersParser, string $configurationClass, array \
                 $defaultParameters = [])",
            constructor,
        )
        .method(
            "create(MetadataInterface $metadata, Request $request): RequestConfiguration",
            create,
        )
        .method(
            "private parseApiParameters(Request $request): array",
            parse_api_parameters,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let parameters_parser = &args[0];
    let configuration_class = &args[1];
    let default_parameters = &args[2];
    this.set("parametersParser", parameters_parser.clone())?;
    this.set("configurationClass", configuration_class.clone())?;
    this.set("defaultParameters", default_parameters.clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let metadata = &args[0];
    let request = &args[1];
    let mut parameters = php::array_merge(&[
        &this.get("defaultParameters")?,
        &this.call("parseApiParameters", &[request])?,
    ])?;
    parameters = this
        .get("parametersParser")?
        .call("parseRequestValues", &[&parameters, request])?;
    construct(
        &this.get("configurationClass")?.text()?,
        &[
            metadata,
            request,
            &construct(
                r"Sylius\Bundle\ResourceBundle\Controller\Parameters",
                &[&parameters],
            )?,
        ],
    )
}

/// `parseApiParameters()`.
fn parse_api_parameters(_: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let mut parameters = request.get("attributes")?.call(
        "get",
        &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
    )?;
    let api_version_headers = request
        .get("headers")?
        .call("all", &[&Value::from("Accept")])?;
    for (_, api_version_header) in api_version_headers.pairs()? {
        let matches = php::preg_groups(&[
            &Value::from(r"/(v|version)=(?P<version>[0-9\.]+)/i"),
            &api_version_header,
        ])?;
        if !matches.is_null() {
            php::assign(
                &mut parameters,
                &[Some("serialization_version".into())],
                matches.item(&Value::from("version"))?,
            )?;
        }
    }
    let allowed_serialization_groups = php::array_merge(&[
        &match parameters.item(&Value::from("allowed_serialization_groups"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
        &match parameters.item(&Value::from("serialization_groups"))? {
            Value::Null => Value::from(PhpArray::new()),
            value => value,
        },
    ])?;
    let api_groups_headers = request
        .get("headers")?
        .call("all", &[&Value::from("Accept")])?;
    for (_, api_groups_header) in api_groups_headers.pairs()? {
        let matches = php::preg_groups(&[
            &Value::from(r"/(g|groups)=(?P<groups>[a-z,_\s]+)/i"),
            &api_groups_header,
        ])?;
        if !matches.is_null() {
            php::assign(
                &mut parameters,
                &[Some("serialization_groups".into())],
                php::array_intersect(&[
                    &allowed_serialization_groups,
                    &php::array_map(&[
                        &Value::from("trim"),
                        &php::explode(&[
                            &Value::from(","),
                            &matches.item(&Value::from("groups"))?,
                        ])?,
                    ])?,
                ])?,
            )?;
        }
    }
    Ok(parameters)
}
