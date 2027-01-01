//! The library that reads, changes and writes pictures.
//!
//! The services of the bundle need its objects; the work with pictures
//! itself is not here yet, and a call of it is an error.
//!
//! Upstream: imagine/imagine src/Gd/Imagine.php

use php_class::prelude::*;

/// Registers the classes.
pub(crate) fn declare() {
    Class::new(r"Imagine\Image\Metadata\ExifMetadataReader")
        .implements(&[r"Imagine\Image\Metadata\MetadataReaderInterface"])
        .register();
    Class::new(r"Imagine\Gd\Imagine")
        .implements(&[r"Imagine\Image\ImagineInterface"])
        .property("private $metadataReader")
        .setter("setMetadataReader($metadataReader)", "metadataReader")
        .getter("getMetadataReader()", "metadataReader")
        .register();
}
