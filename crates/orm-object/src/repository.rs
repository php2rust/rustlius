//! The repository of an entity class.
//!
//! Upstream: doctrine/orm src/EntityRepository.php

use php_class::prelude::*;
use php2rs_doctrine_orm::run_now::run_now;

use crate::criteria::criteria_of;
use crate::manager::{find_by, manager_of};
use crate::{metadata, query_builder};

const CLASS: &str = r"Doctrine\ORM\EntityRepository";

pub(crate) fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Doctrine\Persistence\ObjectRepository",
            r"Doctrine\Common\Collections\Selectable",
        ])
        .property("private $em")
        .property("private $class")
        .property("private $entityName")
        .method("__construct($em, $class)", constructor)
        .method(
            "createQueryBuilder(string $alias, ?string $indexBy = null)",
            create_query_builder,
        )
        .method("find($id, $lockMode = null, $lockVersion = null)", find)
        .method("findAll(): array", |this, _| {
            this.call("findBy", &[&PhpArray::new().into()])
        })
        .method(
            "findBy(array $criteria, ?array $orderBy = null, $limit = null, $offset = null): array",
            |this, args| find_by(&manager(this)?, &entity_name(this)?, args),
        )
        .method(
            "findOneBy(array $criteria, ?array $orderBy = null): ?object",
            find_one_by,
        )
        .method("count(array $criteria = []): int", count)
        .method("matching(Criteria $criteria)", matching)
        .method("__call(string $method, array $arguments)", magic_call)
        .getter("protected getEntityName(): string", "entityName")
        .getter("getClassName(): string", "entityName")
        .getter("protected getEntityManager()", "em")
        .getter("protected getClassMetadata()", "class")
        .register();
}

fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("entityName", metadata::name_of(&args[1])?.as_str())?;
    this.set("em", args[0].clone())?;
    this.set("class", args[1].clone())?;
    Ok(Value::Null)
}

fn manager(
    this: &Value,
) -> Outcome<
    std::sync::Arc<dyn php2rs_doctrine_orm::entity_manager_interface::EntityManagerInterface>,
> {
    let manager = this.get("em")?;
    if let Some(manager) = manager.as_object() {
        manager_of(manager)
    } else {
        let class = this.as_object().map(|object| object.class().to_owned());
        let class = class.unwrap_or_default();
        let message = format!("The repository \"{class}\" has no manager");
        Err(Thrown::new("Error", message, 0))
    }
}

fn entity_name(this: &Value) -> Outcome<String> {
    this.get("entityName")?.text()
}

fn create_query_builder(this: &Value, args: &[Value]) -> Outcome {
    let builder = query_builder::object_of(&manager(this)?);
    builder.call("select", &[&args[0]])?;
    builder.call("from", &[&this.get("entityName")?, &args[0], &args[1]])
}

fn find(this: &Value, args: &[Value]) -> Outcome {
    let name = this.get("entityName")?;
    this.get("em")?
        .call("find", &[&name, &args[0], &args[1], &args[2]])
}

fn find_one_by(this: &Value, args: &[Value]) -> Outcome {
    let repository = manager(this)?.get_repository(&entity_name(this)?)?;
    let criteria = crate::arguments::array(args, 0);
    let order = crate::arguments::optional_array(args, 1);
    let found = run_now(repository.find_one_by(&criteria, order.as_ref()))?;
    Ok(found.map_or(Value::Null, Value::Object))
}

fn count(this: &Value, args: &[Value]) -> Outcome {
    let repository = manager(this)?.get_repository(&entity_name(this)?)?;
    Ok(run_now(repository.count(&crate::arguments::array(args, 0)))?.into())
}

fn matching(this: &Value, args: &[Value]) -> Outcome {
    let repository = manager(this)?.get_repository(&entity_name(this)?)?;
    Ok(repository.matching(&criteria_of(&args[0])?)?.value())
}

/// `findByCode('x')`, `findOneByCode('x')` and `countByCode('x')`.
fn magic_call(this: &Value, args: &[Value]) -> Outcome {
    let name = args[0].text()?;
    let repository = manager(this)?.get_repository(&entity_name(this)?)?;
    let arguments = crate::arguments::array(args, 1);
    run_now(repository.call(&name, arguments.values().cloned().collect()))
}
