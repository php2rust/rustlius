//! `TagRenderer`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Asset/TagRenderer.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Asset\TagRenderer";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Contracts\Service\ResetInterface"])
        .import(&[
            r"Symfony\Component\Asset\Packages",
            r"Symfony\Contracts\EventDispatcher\EventDispatcherInterface",
        ])
        .property("private $entrypointLookupCollection")
        .property("private $packages")
        .property("private $defaultAttributes")
        .property("private $defaultScriptAttributes")
        .property("private $defaultLinkAttributes")
        .property("private $eventDispatcher")
        .property("private $renderedFiles = []")
        .property("private $renderedFilesWithAttributes = []")
        .method(
            "__construct(\
                 EntrypointLookupCollectionInterface $entrypointLookupCollection, Packages \
                 $packages, array $defaultAttributes = [], array $defaultScriptAttributes = [], \
                 array $defaultLinkAttributes = [], ?EventDispatcherInterface $eventDispatcher \
                 = null)",
            constructor,
        )
        .method(
            "renderWebpackScriptTags(\
                 string $entryName, ?string $packageName = null, ?string $entrypointName = \
                 null, array $extraAttributes = [], bool $includeAttributes = false): string",
            render_webpack_script_tags,
        )
        .method(
            "renderWebpackLinkTags(\
                 string $entryName, ?string $packageName = null, ?string $entrypointName = \
                 null, array $extraAttributes = []): string",
            render_webpack_link_tags,
        )
        .method(
            "getRenderedScripts(bool $includeAttributes = false): array",
            get_rendered_scripts,
        )
        .method(
            "getRenderedStyles(bool $includeAttributes = false): array",
            get_rendered_styles,
        )
        .getter("getDefaultAttributes(): array", "defaultAttributes")
        .method("reset(): void", reset)
        .method(
            "private getAssetPath(string $assetPath, ?string $packageName = null): string",
            get_asset_path,
        )
        .method(
            "private getEntrypointLookup(string $buildName): EntrypointLookupInterface",
            get_entrypoint_lookup,
        )
        .method(
            "private convertArrayToAttributes(array $attributesMap): string",
            convert_array_to_attributes,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entrypoint_lookup_collection = &args[0];
    let packages = &args[1];
    let default_attributes = &args[2];
    let default_script_attributes = &args[3];
    let default_link_attributes = &args[4];
    let event_dispatcher = &args[5];
    this.set(
        "entrypointLookupCollection",
        entrypoint_lookup_collection.clone(),
    )?;
    this.set("packages", packages.clone())?;
    this.set("defaultAttributes", default_attributes.clone())?;
    this.set("defaultScriptAttributes", default_script_attributes.clone())?;
    this.set("defaultLinkAttributes", default_link_attributes.clone())?;
    this.set("eventDispatcher", event_dispatcher.clone())?;
    this.call("reset", &[])?;
    Ok(Value::Null)
}

/// `renderWebpackScriptTags()`.
fn render_webpack_script_tags(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let package_name = &args[1];
    let mut entrypoint_name = args[2].clone();
    let extra_attributes = &args[3];
    entrypoint_name = match entrypoint_name.clone() {
        value if value.is_truthy() => value,
        _ => "_default".into(),
    };
    let mut script_tags = Value::from(PhpArray::new());
    let entry_point_lookup = this.call("getEntrypointLookup", &[&entrypoint_name])?;
    let integrity_hashes = if entry_point_lookup
        .is_a(r"Symfony\WebpackEncoreBundle\Asset\IntegrityDataProviderInterface")
    {
        entry_point_lookup.call("getIntegrityData", &[])?
    } else {
        Value::from(PhpArray::new())
    };
    for (_, filename) in entry_point_lookup
        .call("getJavaScriptFiles", &[entry_name])?
        .pairs()?
    {
        let mut attributes = Value::from(PhpArray::new());
        php::assign(
            &mut attributes,
            &[Some("src".into())],
            this.call("getAssetPath", &[&filename, package_name])?,
        )?;
        attributes = php::array_merge(&[
            &attributes,
            &this.get("defaultAttributes")?,
            &this.get("defaultScriptAttributes")?,
            extra_attributes,
        ])?;
        if integrity_hashes.has_item(&filename)? {
            php::assign(
                &mut attributes,
                &[Some("integrity".into())],
                integrity_hashes.item(&filename)?,
            )?;
        }
        let mut event = construct(
            r"Symfony\WebpackEncoreBundle\Event\RenderAssetTagEvent",
            &[
                &Value::from("script"),
                &attributes.item(&Value::from("src"))?,
                &attributes,
            ],
        )?;
        if !this.get("eventDispatcher")?.is_null() {
            event = this.get("eventDispatcher")?.call("dispatch", &[&event])?;
        }
        attributes = event.call("getAttributes", &[])?;
        php::assign(
            &mut script_tags,
            &[None],
            php::sprintf(&[
                &Value::from("<script %s></script>"),
                &this.call("convertArrayToAttributes", &[&attributes])?,
            ])?,
        )?;
        this.assign_item(
            "renderedFiles",
            &[Some("scripts".into()), None],
            attributes.item(&Value::from("src"))?,
        )?;
        this.assign_item(
            "renderedFilesWithAttributes",
            &[Some("scripts".into()), None],
            attributes.clone(),
        )?;
    }
    php::implode(&[&Value::from(""), &script_tags])
}

/// `renderWebpackLinkTags()`.
fn render_webpack_link_tags(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let package_name = &args[1];
    let mut entrypoint_name = args[2].clone();
    let extra_attributes = &args[3];
    entrypoint_name = match entrypoint_name.clone() {
        value if value.is_truthy() => value,
        _ => "_default".into(),
    };
    let mut script_tags = Value::from(PhpArray::new());
    let entry_point_lookup = this.call("getEntrypointLookup", &[&entrypoint_name])?;
    let integrity_hashes = if entry_point_lookup
        .is_a(r"Symfony\WebpackEncoreBundle\Asset\IntegrityDataProviderInterface")
    {
        entry_point_lookup.call("getIntegrityData", &[])?
    } else {
        Value::from(PhpArray::new())
    };
    for (_, filename) in entry_point_lookup
        .call("getCssFiles", &[entry_name])?
        .pairs()?
    {
        let mut attributes = Value::from(PhpArray::new());
        php::assign(&mut attributes, &[Some("rel".into())], "stylesheet".into())?;
        php::assign(
            &mut attributes,
            &[Some("href".into())],
            this.call("getAssetPath", &[&filename, package_name])?,
        )?;
        attributes = php::array_merge(&[
            &attributes,
            &this.get("defaultAttributes")?,
            &this.get("defaultLinkAttributes")?,
            extra_attributes,
        ])?;
        if integrity_hashes.has_item(&filename)? {
            php::assign(
                &mut attributes,
                &[Some("integrity".into())],
                integrity_hashes.item(&filename)?,
            )?;
        }
        let event = construct(
            r"Symfony\WebpackEncoreBundle\Event\RenderAssetTagEvent",
            &[
                &Value::from("link"),
                &attributes.item(&Value::from("href"))?,
                &attributes,
            ],
        )?;
        if !this.get("eventDispatcher")?.is_null() {
            this.get("eventDispatcher")?.call("dispatch", &[&event])?;
        }
        attributes = event.call("getAttributes", &[])?;
        php::assign(
            &mut script_tags,
            &[None],
            php::sprintf(&[
                &Value::from("<link %s>"),
                &this.call("convertArrayToAttributes", &[&attributes])?,
            ])?,
        )?;
        this.assign_item(
            "renderedFiles",
            &[Some("styles".into()), None],
            attributes.item(&Value::from("href"))?,
        )?;
        this.assign_item(
            "renderedFilesWithAttributes",
            &[Some("styles".into()), None],
            attributes.clone(),
        )?;
    }
    php::implode(&[&Value::from(""), &script_tags])
}

/// `getRenderedScripts()`.
fn get_rendered_scripts(this: &Value, args: &[Value]) -> Outcome {
    let include_attributes = &args[0];
    Ok(if include_attributes.is_truthy() {
        this.get("renderedFilesWithAttributes")?
            .item(&Value::from("scripts"))?
    } else {
        this.get("renderedFiles")?.item(&Value::from("scripts"))?
    })
}

/// `getRenderedStyles()`.
fn get_rendered_styles(this: &Value, args: &[Value]) -> Outcome {
    let include_attributes = &args[0];
    Ok(if include_attributes.is_truthy() {
        this.get("renderedFilesWithAttributes")?
            .item(&Value::from("styles"))?
    } else {
        this.get("renderedFiles")?.item(&Value::from("styles"))?
    })
}

/// `reset()`.
fn reset(this: &Value, _: &[Value]) -> Outcome {
    this.set("renderedFilesWithAttributes", Value::from(php_array!["scripts" => Value::from(PhpArray::new()), "styles" => Value::from(PhpArray::new())]))?;
    this.set("renderedFiles", this.get("renderedFilesWithAttributes")?)?;
    Ok(Value::Null)
}

/// `getAssetPath()`.
fn get_asset_path(this: &Value, args: &[Value]) -> Outcome {
    let asset_path = &args[0];
    let package_name = &args[1];
    if this.get("packages")?.is_null() {
        return Err(php::exception(
            "Exception",
            &[&Value::from(
                "To render the script or link tags, run \"composer require symfony/asset\".",
            )],
        )?);
    }
    match php::attempt(|| {
        this.get("packages")?
            .call("getUrl", &[asset_path, package_name])
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\Asset\Exception\AssetNotFoundException"],
            ) =>
        {
            Ok(asset_path.clone())
        }
        Err(thrown) => Err(thrown),
    }
}

/// `getEntrypointLookup()`.
fn get_entrypoint_lookup(this: &Value, args: &[Value]) -> Outcome {
    let build_name = &args[0];
    this.get("entrypointLookupCollection")?
        .call("getEntrypointLookup", &[build_name])
}

/// `convertArrayToAttributes()`.
fn convert_array_to_attributes(_: &Value, args: &[Value]) -> Outcome {
    let mut attributes_map = args[0].clone();
    attributes_map = php::array_filter(&[
        &attributes_map,
        &php::closure(move |args| {
            let value = &args[0];
            Ok(Value::from(!same(&Value::from(false), value)))
        }),
    ])?;
    php::implode(&[
        &Value::from(" "),
        &php::array_map(&[
            &php::closure(move |args| {
                let key = &args[0];
                let value = &args[1];
                if same(&Value::from(true), value) || value.is_null() {
                    return Ok(key.clone());
                }
                php::sprintf(&[
                    &Value::from("%s=\"%s\""),
                    key,
                    &php::htmlentities(&[value])?,
                ])
            }),
            &php::array_keys(&[&attributes_map])?,
            &attributes_map,
        ])?,
    ])
}
