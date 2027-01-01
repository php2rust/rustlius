//! `AvatarImageRepository`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Doctrine/ORM/AvatarImageRepository.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Doctrine\ORM\AvatarImageRepository";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Doctrine\ORM\EntityRepository")
        .implements(&[r"Sylius\Component\Core\Repository\AvatarImageRepositoryInterface"])
        .import(&[r"Sylius\Component\Core\Model\ImageInterface"])
        .method(
            "findOneByOwnerId(string $id): ?ImageInterface",
            find_one_by_owner_id,
        )
        .register();
}

/// `findOneByOwnerId()`.
fn find_one_by_owner_id(this: &Value, args: &[Value]) -> Outcome {
    let id = &args[0];
    this.call("createQueryBuilder", &[&Value::from("o")])?
        .call("andWhere", &[&Value::from("o.owner = :ownerId")])?
        .call("setParameter", &[&Value::from("ownerId"), id])?
        .call("getQuery", &[])?
        .call("getOneOrNullResult", &[])
}
