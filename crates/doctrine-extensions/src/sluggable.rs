//! `<gedmo:slug/>`: not ported. No entity of the shop has it, but its
//! configuration names the listener. An entity with a slug is refused, so
//! that it does not stay empty without a message.
//!
//! Upstream: gedmo/doctrine-extensions src/Sluggable/SluggableListener.php

use php_class::Outcome;
use php2rs_doctrine_orm::event::LoadClassMetadataEventArgs;
use php2rs_doctrine_orm::mapping::ClassMetadataInfo;
use php2rs_doctrine_orm::mapping::driver::XmlElement;

use crate::mapping::{Configurations, Mapping, fields, invalid};

/// The name of the class.
pub const CLASS: &str = r"Gedmo\Sluggable\SluggableListener";

static CONFIGURATIONS: Configurations<Slugs> = Configurations::new();

#[derive(Clone, Default, PartialEq, Eq)]
struct Slugs;

impl Mapping for Slugs {
    fn read(&mut self, element: &XmlElement, class: &ClassMetadataInfo) -> Outcome<()> {
        match fields(element, "slug").first() {
            Some((field, _)) => Err(invalid(format!(
                "The slug in the field [{field}] of the class {} is not ported",
                class.get_name()
            ))),
            None => Ok(()),
        }
    }
}

/// `SluggableListener`.
#[derive(Default)]
pub struct SluggableListener;

impl SluggableListener {
    /// `loadClassMetadata()`.
    ///
    /// # Errors
    ///
    /// The entity has a slug.
    #[expect(clippy::unused_self, reason = "a method of a listener")]
    pub fn load_class_metadata(&self, args: &LoadClassMetadataEventArgs) -> Outcome<()> {
        CONFIGURATIONS
            .get(args.get_object_manager(), args.get_class_metadata())
            .map(drop)
    }
}
