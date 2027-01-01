//! The configuration `stof_doctrine_extensions`.
//!
//! Upstream: stof/doctrine-extensions-bundle
//! DependencyInjection/Configuration.php

use symfony_config::Error;
use symfony_config::definition::builder::TreeBuilder;

/// The behaviours that a connection can have.
const BEHAVIOURS: [&str; 11] = [
    "translatable",
    "timestampable",
    "blameable",
    "sluggable",
    "tree",
    "loggable",
    "ip_traceable",
    "sortable",
    "softdeleteable",
    "uploadable",
    "reference_integrity",
];

/// The classes of the listeners.
const CLASSES: [(&str, &str); 10] = [
    ("translatable", "Gedmo\\Translatable\\TranslatableListener"),
    (
        "timestampable",
        "Gedmo\\Timestampable\\TimestampableListener",
    ),
    ("blameable", "Gedmo\\Blameable\\BlameableListener"),
    ("sluggable", "Gedmo\\Sluggable\\SluggableListener"),
    ("tree", "Gedmo\\Tree\\TreeListener"),
    ("loggable", "Gedmo\\Loggable\\LoggableListener"),
    ("sortable", "Gedmo\\Sortable\\SortableListener"),
    (
        "softdeleteable",
        "Gedmo\\SoftDeleteable\\SoftDeleteableListener",
    ),
    ("uploadable", "Gedmo\\Uploadable\\UploadableListener"),
    (
        "reference_integrity",
        "Gedmo\\ReferenceIntegrity\\ReferenceIntegrityListener",
    ),
];

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("stof_doctrine_extensions")?;
    let root = tree.get_root_node().children();
    for driver in ["orm", "mongodb"] {
        let connection = root
            .array_node(driver, None)?
            .use_attribute_as_key("id", true)
            .array_prototype()?
            .children();
        for behaviour in BEHAVIOURS {
            connection.scalar_node(behaviour)?.default_false()?;
        }
    }
    let classes = root
        .array_node("class", None)?
        .add_defaults_if_not_set()
        .children();
    for (name, class) in CLASSES {
        classes
            .scalar_node(name)?
            .cannot_be_empty()?
            .default_value(class)?;
    }
    root.array_node("softdeleteable", None)?
        .add_defaults_if_not_set()
        .children()
        .boolean_node("handle_post_flush_event")?
        .default_false()?;
    let uploads = root
        .array_node("uploadable", None)?
        .add_defaults_if_not_set()
        .children();
    uploads
        .scalar_node("default_file_path")?
        .cannot_be_empty()?
        .default_null()?;
    uploads
        .scalar_node("mime_type_guesser_class")?
        .cannot_be_empty()?
        .default_value("Stof\\DoctrineExtensionsBundle\\Uploadable\\MimeTypeGuesserAdapter")?;
    uploads
        .scalar_node("default_file_info_class")?
        .cannot_be_empty()?
        .default_value("Stof\\DoctrineExtensionsBundle\\Uploadable\\UploadedFileInfo")?;
    uploads
        .boolean_node("validate_writable_directory")?
        .default_true()?;
    root.scalar_node("default_locale")?
        .cannot_be_empty()?
        .default_value("en")?;
    for name in [
        "translation_fallback",
        "persist_default_translation",
        "skip_translation_on_load",
    ] {
        root.boolean_node(name)?.default_false()?;
    }
    root.scalar_node("metadata_cache_pool")?.default_null()?;
    Ok(tree)
}
