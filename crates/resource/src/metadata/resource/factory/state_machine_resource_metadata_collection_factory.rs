//! `StateMachineResourceMetadataCollectionFactory`.
//!
//! Upstream: sylius/resource-bundle/src/Component/src/Metadata/Resource/Factory/StateMachineResourceMetadataCollectionFactory.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Resource\Metadata\Resource\Factory\StateMachineResourceMetadataCollectionFactory";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Resource\Metadata\Resource\Factory\ResourceMetadataCollectionFactoryInterface",
        ])
        .import(&[
            r"Sylius\Resource\Metadata\MetadataInterface",
            r"Sylius\Resource\Metadata\Operation",
            r"Sylius\Resource\Metadata\RegistryInterface",
            r"Sylius\Resource\Metadata\Resource\ResourceMetadataCollection",
        ])
        .property("private RegistryInterface $resourceRegistry")
        .property("private ResourceMetadataCollectionFactoryInterface $decorated")
        .property("private ?string $defaultStateMachineComponent")
        .method(
            "__construct(\
                 RegistryInterface $resourceRegistry, \
                 ResourceMetadataCollectionFactoryInterface $decorated, ?string \
                 $defaultStateMachineComponent)",
            constructor,
        )
        .method(
            "create(string $resourceClass): ResourceMetadataCollection",
            create,
        )
        .method(
            "private addDefaults(\
                 MetadataInterface $resourceConfiguration, Operation $operation): Operation",
            add_defaults,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("resourceRegistry", args[0].clone())?;
    this.set("decorated", args[1].clone())?;
    this.set("defaultStateMachineComponent", args[2].clone())?;
    Ok(Value::Null)
}

/// `create()`.
fn create(this: &Value, args: &[Value]) -> Outcome {
    let resource_class = &args[0];
    let mut resource_collection_metadata =
        this.get("decorated")?.call("create", &[resource_class])?;
    for (i, mut resource) in resource_collection_metadata
        .call("getIterator", &[])?
        .pairs()?
    {
        let resource_configuration = this.get("resourceRegistry")?.call(
            "get",
            &[&match resource.call("getAlias", &[])? {
                Value::Null => "".into(),
                value => value,
            }],
        )?;
        let operations = match resource.call("getOperations", &[])? {
            Value::Null => construct(r"Sylius\Resource\Metadata\Operations", &[])?,
            value => value,
        };
        for (_, operation) in operations.pairs()? {
            let key = operation.call("getName", &[])?;
            operations.call(
                "add",
                &[
                    &key,
                    &this.call("addDefaults", &[&resource_configuration, &operation])?,
                ],
            )?;
        }
        resource = resource.call("withOperations", &[&operations])?;
        php::assign(
            &mut resource_collection_metadata,
            &[Some(i.clone())],
            resource.clone(),
        )?;
    }
    Ok(resource_collection_metadata)
}

/// `addDefaults()`.
fn add_defaults(this: &Value, args: &[Value]) -> Outcome {
    let resource_configuration = &args[0];
    let mut operation = args[1].clone();
    if !operation.is_a(r"Sylius\Resource\Metadata\StateMachineAwareOperationInterface") {
        return Ok(operation);
    }
    if operation.call("getStateMachineComponent", &[])?.is_null()
        && php::method_exists(&[
            resource_configuration,
            &Value::from("getStateMachineComponent"),
        ])?
        .is_truthy()
    {
        let state_machine_component =
            match resource_configuration.call("getStateMachineComponent", &[])? {
                Value::Null => this.get("defaultStateMachineComponent")?,
                value => value,
            };
        operation = operation.call("withStateMachineComponent", &[&state_machine_component])?;
    }
    if php::method_exists(&[&operation, &Value::from("getStateMachineTransition")])?.is_truthy()
        && !operation.call("getStateMachineTransition", &[])?.is_null()
        && operation.call("getProcessor", &[])?.is_null()
    {
        operation = operation.call(
            "withProcessor",
            &[&Value::from(
                r"Sylius\Resource\StateMachine\State\ApplyStateMachineTransitionProcessor",
            )],
        )?;
    }
    Ok(operation)
}
