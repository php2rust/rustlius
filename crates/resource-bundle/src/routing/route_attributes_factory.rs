//! `RouteAttributesFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Bundle/Routing/RouteAttributesFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ResourceBundle\Routing\RouteAttributesFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ResourceBundle\Routing\RouteAttributesFactoryInterface"])
        .import(&[r"Symfony\Component\Routing\RouteCollection"])
        .method(
            "createRouteForClass(RouteCollection $routeCollection, string $className): void",
            create_route_for_class,
        )
        .register();
}

/// `createRouteForClass()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn create_route_for_class(_: &Value, args: &[Value]) -> Outcome {
    let route_collection = &args[0];
    let class_name = &args[1];
    let mut attributes = call_static(
        r"Sylius\Resource\Reflection\ClassReflection",
        "getClassAttributes",
        &[
            class_name,
            &Value::from(r"Sylius\Resource\Annotation\SyliusRoute"),
        ],
    )?;
    attributes = php::array_merge(&[
        &attributes,
        &call_static(
            r"Sylius\Resource\Reflection\ClassReflection",
            "getClassAttributes",
            &[
                class_name,
                &Value::from(r"Sylius\Resource\Annotation\SyliusRoute"),
            ],
        )?,
    ])?;
    for (_, reflection_attribute) in attributes.pairs()? {
        let arguments = reflection_attribute.call("getArguments", &[])?;
        assert::key_exists(&[
            &arguments,
            &Value::from("name"),
            &Value::from("Your route should have a name attribute."),
        ])?;
        let mut sylius_options = Value::from(PhpArray::new());
        if arguments.has_item(&Value::from("template"))? {
            php::assign(
                &mut sylius_options,
                &[Some("template".into())],
                arguments.item(&Value::from("template"))?,
            )?;
        }
        if arguments.has_item(&Value::from("vars"))? {
            php::assign(
                &mut sylius_options,
                &[Some("vars".into())],
                arguments.item(&Value::from("vars"))?,
            )?;
        }
        if arguments.has_item(&Value::from("criteria"))? {
            php::assign(
                &mut sylius_options,
                &[Some("criteria".into())],
                arguments.item(&Value::from("criteria"))?,
            )?;
        }
        if arguments.has_item(&Value::from("repository"))? {
            php::assign(
                &mut sylius_options,
                &[Some("repository".into())],
                arguments.item(&Value::from("repository"))?,
            )?;
        }
        if arguments.has_item(&Value::from("serializationGroups"))? {
            php::assign(
                &mut sylius_options,
                &[Some("serialization_groups".into())],
                arguments.item(&Value::from("serializationGroups"))?,
            )?;
        }
        if arguments.has_item(&Value::from("serializationVersion"))? {
            php::assign(
                &mut sylius_options,
                &[Some("serialization_version".into())],
                arguments.item(&Value::from("serializationVersion"))?,
            )?;
        }
        if arguments.has_item(&Value::from("form"))? {
            php::assign(
                &mut sylius_options,
                &[Some("form".into())],
                arguments.item(&Value::from("form"))?,
            )?;
        }
        if arguments.has_item(&Value::from("section"))? {
            php::assign(
                &mut sylius_options,
                &[Some("section".into())],
                arguments.item(&Value::from("section"))?,
            )?;
        }
        if arguments.has_item(&Value::from("permission"))? {
            php::assign(
                &mut sylius_options,
                &[Some("permission".into())],
                arguments.item(&Value::from("permission"))?,
            )?;
        }
        if arguments.has_item(&Value::from("grid"))? {
            php::assign(
                &mut sylius_options,
                &[Some("grid".into())],
                arguments.item(&Value::from("grid"))?,
            )?;
        }
        if arguments.has_item(&Value::from("csrfProtection"))? {
            php::assign(
                &mut sylius_options,
                &[Some("csrf_protection".into())],
                arguments.item(&Value::from("csrfProtection"))?,
            )?;
        }
        if arguments.has_item(&Value::from("redirect"))? {
            php::assign(
                &mut sylius_options,
                &[Some("redirect".into())],
                arguments.item(&Value::from("redirect"))?,
            )?;
        }
        if arguments.has_item(&Value::from("stateMachine"))? {
            php::assign(
                &mut sylius_options,
                &[Some("state_machine".into())],
                arguments.item(&Value::from("stateMachine"))?,
            )?;
        }
        if arguments.has_item(&Value::from("event"))? {
            php::assign(
                &mut sylius_options,
                &[Some("event".into())],
                arguments.item(&Value::from("event"))?,
            )?;
        }
        if arguments.has_item(&Value::from("returnContent"))? {
            php::assign(
                &mut sylius_options,
                &[Some("return_content".into())],
                arguments.item(&Value::from("returnContent"))?,
            )?;
        }
        let route = construct(
            r"Symfony\Component\Routing\Route",
            &[
                &arguments.item(&Value::from("path"))?,
                &Value::from(
                    php_array!["_controller" => match arguments.item(&Value::from("controller"))? { Value::Null => Value::Null, value => value }, "_sylius" => sylius_options.clone()],
                ),
                &match arguments.item(&Value::from("requirements"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &match arguments.item(&Value::from("options"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &match arguments.item(&Value::from("host"))? {
                    Value::Null => "".into(),
                    value => value,
                },
                &match arguments.item(&Value::from("schemes"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
                &match arguments.item(&Value::from("methods"))? {
                    Value::Null => Value::from(PhpArray::new()),
                    value => value,
                },
            ],
        )?;
        route_collection.call(
            "add",
            &[
                &arguments.item(&Value::from("name"))?,
                &route,
                &match arguments.item(&Value::from("priority"))? {
                    Value::Null => Value::from(0),
                    value => value,
                },
            ],
        )?;
    }
    Ok(Value::Null)
}
