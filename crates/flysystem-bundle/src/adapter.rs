//! The adapters: their options and their services.
//!
//! Upstream: league/flysystem-bundle Adapter/Builder/

use package_bundle::registry::reference;
use php2rs_compatibility_tools::value::ops::to_int;
use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};
use symfony_config::{Error as ConfigError, Processor};
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::definition::Definition;
use symfony_dependency_injection::exception::{Error, Result};

use crate::{LAZY_FACTORY, TAG, storage_tag};

/// The adapters of upstream that need the service of a company or a
/// server. They are not ported.
const NOT_PORTED: [&str; 9] = [
    "asyncaws", "aws", "azure", "ftp", "gcloud", "gridfs", "sftp", "webdav", "bunnycdn",
];

/// An adapter that the configuration can name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adapter {
    /// The storage is chosen when the program runs.
    Lazy,
    /// A directory of the server.
    Local,
    /// The memory of the program, for tests.
    Memory,
}

impl Adapter {
    /// All adapters, in the order of the configuration.
    pub const ALL: [Self; 3] = [Self::Lazy, Self::Local, Self::Memory];

    /// The name in the configuration.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Lazy => "lazy",
            Self::Local => "local",
            Self::Memory => "memory",
        }
    }

    /// The adapter with `name`; `None` when it is the id of a service.
    pub fn find(name: &str) -> Result<Option<Self>> {
        if NOT_PORTED.contains(&name) {
            return Err(Error::logic(format!(
                "Missing package, to use the \"{name}\" adapter."
            )));
        }
        Ok(Self::ALL.into_iter().find(|adapter| adapter.name() == name))
    }

    /// `addConfiguration()`.
    pub fn configure<P: BuilderParent>(
        self,
        options: &NodeBuilder<P>,
    ) -> std::result::Result<(), ConfigError> {
        match self {
            Self::Lazy => {
                options
                    .scalar_node("source")?
                    .is_required()?
                    .cannot_be_empty()?;
            }
            Self::Local => {
                options.scalar_node("directory")?.is_required()?;
                options.integer_node("lock")?.default_value(0)?;
                options.boolean_node("skip_links")?.default_false()?;
                options
                    .boolean_node("lazy_root_creation")?
                    .default_false()?;
                add_permissions(options)?;
            }
            Self::Memory => {}
        }
        Ok(())
    }

    /// The options of the old format `adapter: local`, with their defaults
    /// (`configureOptions()`).
    pub fn resolve(self, options: PhpArray) -> std::result::Result<PhpArray, ConfigError> {
        let tree = TreeBuilder::new(self.name())?;
        self.configure(&tree.get_root_node().children())?;
        Processor::new().process(&tree.build_tree()?, &php_array![options])
    }

    /// `createAdapter()`: the id of the adapter's service; `None` when the
    /// storage itself is made.
    pub fn create(
        self,
        container: &mut ContainerBuilder,
        storage: &str,
        options: &PhpArray,
        directory_visibility: Option<&str>,
    ) -> Result<Option<String>> {
        let id = format!("flysystem.adapter.{storage}");
        match self {
            Self::Lazy => {
                container
                    .register(storage, Some("League\\Flysystem\\FilesystemOperator"))?
                    .set_public(false)
                    .set_factory(php_array![reference(LAZY_FACTORY), "createStorage"])
                    .set_argument(0, config::get(options, "source").clone())
                    .set_argument(1, storage)
                    .add_tag(TAG, storage_tag(storage));
                return Ok(None);
            }
            Self::Local => {
                const DISALLOW_LINKS: i64 = 2;
                const SKIP_LINKS: i64 = 1;
                let links = if config::truthy(options, "skip_links") {
                    SKIP_LINKS
                } else {
                    DISALLOW_LINKS
                };
                let permissions = config::array(options, "permissions");
                container
                    .register(
                        &id,
                        Some("League\\Flysystem\\Local\\LocalFilesystemAdapter"),
                    )?
                    .set_argument(0, config::get(options, "directory").clone())
                    .set_argument(
                        1,
                        visibility(&permissions, directory_visibility.unwrap_or("private")),
                    )
                    .set_argument(2, config::get(options, "lock").clone())
                    .set_argument(3, links)
                    .set_argument(4, Value::Null)
                    .set_argument(5, config::get(options, "lazy_root_creation").clone());
            }
            Self::Memory => {
                container.register(
                    &id,
                    Some("League\\Flysystem\\InMemory\\InMemoryFilesystemAdapter"),
                )?;
            }
        }
        Ok(Some(id))
    }
}

/// `addUnixPermissionsConfiguration()`.
fn add_permissions<P: BuilderParent>(
    options: &NodeBuilder<P>,
) -> std::result::Result<(), ConfigError> {
    let permissions = options
        .array_node("permissions", None)?
        .add_defaults_if_not_set()
        .children();
    for (kind, public, private) in [("file", 0o644, 0o600), ("dir", 0o755, 0o700)] {
        let modes = permissions
            .array_node(kind, None)?
            .add_defaults_if_not_set()
            .children();
        modes.integer_node("public")?.default_value(public)?;
        modes.integer_node("private")?.default_value(private)?;
    }
    Ok(())
}

/// `createUnixDefinition()`.
fn visibility(permissions: &PhpArray, directories: &str) -> Definition {
    const CLASS: &str = "League\\Flysystem\\UnixVisibility\\PortableVisibilityConverter";
    let modes = |kind: &str| {
        let modes = config::array(permissions, kind);
        php_array![
            "public" => to_int(config::get(&modes, "public")),
            "private" => to_int(config::get(&modes, "private")),
        ]
    };
    let definition = Definition::new(Some(CLASS), PhpArray::new());
    definition
        .set_factory(php_array![CLASS, "fromArray"])
        .add_argument(php_array!["file" => modes("file"), "dir" => modes("dir")])
        .add_argument(directories)
        .set_shared(false);
    definition
}
