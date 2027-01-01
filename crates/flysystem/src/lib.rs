//! Port of league/flysystem and its local adapter: files behind one
//! interface.
//!
//! Streams, the MIME type of a file, several file systems behind one
//! (`MountManager`) and addresses of files are not ported.
//!
//! Upstream: league/flysystem src

mod config;
mod corrupted_path_detected;
mod directory_attributes;
mod directory_listing;
mod file_attributes;
mod filesystem;
mod invalid_visibility_provided;
mod local_filesystem_adapter;
mod path_prefixer;
mod path_traversal_detected;
mod portable_visibility_guard;
mod proxy_array_access;
mod symbolic_link_encountered;
mod unable_to_check_directory_existence;
mod unable_to_check_existence;
mod unable_to_check_file_existence;
mod unable_to_copy_file;
mod unable_to_create_directory;
mod unable_to_delete_directory;
mod unable_to_delete_file;
mod unable_to_list_contents;
mod unable_to_move_file;
mod unable_to_provide_checksum;
mod unable_to_read_file;
mod unable_to_retrieve_metadata;
mod unable_to_set_visibility;
mod unable_to_write_file;
mod unix_visibility;
mod whitespace_path_normalizer;

use std::sync::Once;

/// Registers the classes of the package.
pub fn declare() {
    static DECLARED: Once = Once::new();
    DECLARED.call_once(|| {
        config::declare();
        corrupted_path_detected::declare();
        directory_attributes::declare();
        directory_listing::declare();
        file_attributes::declare();
        filesystem::declare();
        invalid_visibility_provided::declare();
        local_filesystem_adapter::declare();
        path_prefixer::declare();
        path_traversal_detected::declare();
        portable_visibility_guard::declare();
        symbolic_link_encountered::declare();
        unable_to_check_directory_existence::declare();
        unable_to_check_existence::declare();
        unable_to_check_file_existence::declare();
        unable_to_copy_file::declare();
        unable_to_create_directory::declare();
        unable_to_delete_directory::declare();
        unable_to_delete_file::declare();
        unable_to_list_contents::declare();
        unable_to_move_file::declare();
        unable_to_provide_checksum::declare();
        unable_to_read_file::declare();
        unable_to_retrieve_metadata::declare();
        unable_to_set_visibility::declare();
        unable_to_write_file::declare();
        unix_visibility::declare();
        whitespace_path_normalizer::declare();
    });
}
