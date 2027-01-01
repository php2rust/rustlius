//! The files and directories with the resources of the API: those of each
//! bundle and those of the configuration.
//!
//! Upstream: api-platform/symfony Bundle/DependencyInjection/ApiPlatformExtension.php

use std::sync::Arc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use symfony_config::resource::DirectoryResource;
use symfony_dependency_injection::bundle_support::{config, mapping_files};
use symfony_dependency_injection::container_builder::{ContainerBuilder, TrackContents};
use symfony_dependency_injection::exception::{Error, Result};
use symfony_finder::fs;

/// The files that describe a resource, in a directory.
const PATTERN: &str = "/\\.(xml|ya?ml|php)$/";

/// The files with resources, by their format.
#[derive(Debug, Default)]
pub struct ResourceFiles {
    /// The XML files.
    pub xml: PhpArray,
    /// The YAML files.
    pub yaml: PhpArray,
}

impl ResourceFiles {
    /// Adds the file `path` with `extension`.
    fn add(&mut self, extension: &str, path: &str) {
        let files = if extension == "xml" {
            &mut self.xml
        } else {
            &mut self.yaml
        };
        *files = PhpArray::list(files.values().cloned().chain([Value::from(path)]));
    }

    /// `getResourcesToWatch()`; sets the parameter with the directories.
    ///
    /// The resources that PHP code makes (`mapping.imports`) are refused:
    /// a Rust program cannot run the files.
    pub fn find(container: &mut ContainerBuilder, options: &PhpArray) -> Result<Self> {
        let mapping = config::array(options, "mapping");
        if !config::array(&mapping, "imports").is_empty() {
            return Err(Error::logic(
                "The option \"api_platform.mapping.imports\" names PHP files, which this program cannot run. Use XML or YAML files.",
            ));
        }
        let has_doctrine = config::truthy(&config::array(options, "doctrine"), "enabled");
        let given = config::array(&mapping, "paths");
        let mut paths = bundle_paths(container, has_doctrine)?;
        paths.extend(given.values().map(config::string));
        if given.is_empty() {
            let project = mapping_files::project_dir(container)?;
            let mut names = vec!["config/api_platform", "src/ApiResource"];
            names.extend(has_doctrine.then_some("src/Entity"));
            let directories = names.into_iter().map(|name| format!("{project}/{name}"));
            paths.extend(directories.filter(|path| fs::is_dir(path.as_bytes())));
        }
        let mut files = Self::default();
        let mut directories = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for path in paths.into_iter().filter(|path| seen.insert(path.clone())) {
            if fs::is_dir(path.as_bytes()) {
                files.add_directory(container, &path)?;
                directories.push(Value::from(path));
            } else if container.file_exists(&path, &TrackContents::No)? {
                let extension = path.rsplit_once('.').map_or("", |(_, extension)| extension);
                if !["xml", "yaml", "yml"].contains(&extension) {
                    return Err(Error::runtime(format!(
                        "Unsupported mapping type in \"{path}\", supported types are XML & YAML."
                    )));
                }
                files.add(extension, &path);
            } else {
                return Err(Error::runtime(format!(
                    "Could not open file or directory \"{path}\"."
                )));
            }
        }
        container.set_parameter(
            "api_platform.resource_class_directories",
            PhpArray::list(directories),
        )?;
        Ok(files)
    }

    fn add_directory(&mut self, container: &mut ContainerBuilder, path: &str) -> Result<()> {
        mapping_files::from_dir(container, path, &mut |_, extension, file| {
            self.add(extension, file);
        })?;
        let resource = DirectoryResource::new(path.as_bytes(), Some(PATTERN.as_bytes()))
            .map_err(|error| Error::invalid_argument(error.to_string()))?;
        container.add_resource(Arc::new(resource));
        Ok(())
    }
}

/// `getBundlesResourcesPaths()`: what exists in the directory of each
/// bundle.
fn bundle_paths(container: &mut ContainerBuilder, has_doctrine: bool) -> Result<Vec<String>> {
    let mut names = vec!["ApiResource".to_owned(), "src/ApiResource".to_owned()];
    for extension in [".yaml", ".yml", ".xml", ""] {
        names.push(format!("Resources/config/api_resources{extension}"));
        names.push(format!("config/api_resources{extension}"));
    }
    if has_doctrine {
        names.extend(["Entity".to_owned(), "src/Entity".to_owned()]);
    }
    let bundles = container.get_parameter("kernel.bundles_metadata")?;
    let mut found = Vec::new();
    for bundle in bundles.as_array().into_iter().flat_map(PhpArray::values) {
        let directory = config::string(config::at(bundle, "path"));
        for name in &names {
            let path = format!("{directory}/{name}");
            if container.file_exists(&path, &TrackContents::No)? {
                found.push(path);
            }
        }
    }
    Ok(found)
}
