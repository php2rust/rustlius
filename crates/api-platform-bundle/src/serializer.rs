//! The metadata factory that knows the class of a proxy.
//!
//! Upstream: api-platform/serializer Mapping/Factory/ClassMetadataFactory.php

use std::sync::Arc;

use package_bundle::service::{add_class, typed_argument};
use symfony_dependency_injection::class_metadata::ClassRegistry;
use symfony_serializer::dependency_injection::service_objects::Shared;
use symfony_serializer::mapping::ClassMetadata;
use symfony_serializer::mapping::factory::ClassMetadataFactoryInterface;
use symfony_serializer::{ClassOrObject, Result};

const CLASS: &str = r"ApiPlatform\Serializer\Mapping\Factory\ClassMetadataFactory";
const INTERFACE: &str =
    r"Symfony\Component\Serializer\Mapping\Factory\ClassMetadataFactoryInterface";

/// `ApiPlatform\Serializer\Mapping\Factory\ClassMetadataFactory`.
struct ClassMetadataFactory(Arc<dyn ClassMetadataFactoryInterface>);

impl ClassMetadataFactoryInterface for ClassMetadataFactory {
    fn get_metadata_for(&self, value: ClassOrObject<'_>) -> Result<Arc<ClassMetadata>> {
        let class = real_class_name(value.class());
        self.0.get_metadata_for(ClassOrObject::Class(class))
    }

    fn has_metadata_for(&self, value: ClassOrObject<'_>) -> bool {
        let class = real_class_name(value.class());
        self.0.has_metadata_for(ClassOrObject::Class(class))
    }
}

/// `getRealClassName($className)`: the class behind the name of a proxy
/// of Doctrine or of the proxy manager.
fn real_class_name(class: &str) -> &str {
    if let Some((_, real)) = class.rsplit_once(r"\__CG__\") {
        return real;
    }
    let real = class.rsplit_once(r"\__PM__\");
    real.map_or(class, |(_, real)| {
        real.rsplit_once('\\').map_or(real, |(real, _)| real)
    })
}

/// Gives the class of the factory its constructor.
pub(crate) fn register_classes(classes: &mut ClassRegistry) {
    add_class(classes, CLASS, &[INTERFACE], |arguments| {
        let decorated = typed_argument(
            arguments,
            CLASS,
            (0, "decorated"),
            INTERFACE,
            Shared::<dyn ClassMetadataFactoryInterface>::of,
        )?;
        let factory: Arc<dyn ClassMetadataFactoryInterface> =
            Arc::new(ClassMetadataFactory(decorated));
        Ok(Shared::value(&[CLASS, INTERFACE], factory))
    });
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case::class(r"App\Entity\Book", r"App\Entity\Book")]
    #[case::doctrine(r"Proxies\__CG__\App\Entity\Book", r"App\Entity\Book")]
    #[case::proxy_manager(r"Proxies\__PM__\App\Entity\Book\Generated0a1b", r"App\Entity\Book")]
    fn the_real_class_of_a_proxy(#[case] class: &str, #[case] expected: &str) {
        assert_eq!(super::real_class_name(class), expected);
    }
}
