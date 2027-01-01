//! `EntrypointLookup`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Asset/EntrypointLookup.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookup";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupInterface",
            r"Symfony\WebpackEncoreBundle\Asset\IntegrityDataProviderInterface",
            r"Symfony\Contracts\Service\ResetInterface",
        ])
        .import(&[
            r"Psr\Cache\CacheItemPoolInterface",
            r"Symfony\Contracts\HttpClient\HttpClientInterface",
        ])
        .property("private $entrypointJsonPath")
        .property("private $entriesData")
        .property("private $returnedFiles = []")
        .property("private $cache")
        .property("private $cacheKey")
        .property("private $strictMode")
        .property("private $httpClient")
        .method(
            "__construct(\
                 string $entrypointJsonPath, ?CacheItemPoolInterface $cache = null, ?string \
                 $cacheKey = null, bool $strictMode = true, ?HttpClientInterface $httpClient = \
                 null)",
            constructor,
        )
        .method(
            "getJavaScriptFiles(string $entryName): array",
            get_java_script_files,
        )
        .method("getCssFiles(string $entryName): array", get_css_files)
        .method("getIntegrityData(): array", get_integrity_data)
        .method("reset(): void", reset)
        .method(
            "private getEntryFiles(string $entryName, string $key): array",
            get_entry_files,
        )
        .method(
            "private validateEntryName(string $entryName): void",
            validate_entry_name,
        )
        .method("private getEntriesData(): array", get_entries_data)
        .method("entryExists(string $entryName): bool", entry_exists)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let entrypoint_json_path = &args[0];
    let cache = &args[1];
    let cache_key = &args[2];
    let strict_mode = &args[3];
    let http_client = &args[4];
    this.set("entrypointJsonPath", entrypoint_json_path.clone())?;
    this.set("cache", cache.clone())?;
    this.set("cacheKey", cache_key.clone())?;
    this.set("strictMode", strict_mode.clone())?;
    this.set("httpClient", http_client.clone())?;
    Ok(Value::Null)
}

/// `getJavaScriptFiles()`.
fn get_java_script_files(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    this.call("getEntryFiles", &[entry_name, &Value::from("js")])
}

/// `getCssFiles()`.
fn get_css_files(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    this.call("getEntryFiles", &[entry_name, &Value::from("css")])
}

/// `getIntegrityData()`.
fn get_integrity_data(this: &Value, _: &[Value]) -> Outcome {
    let entries_data = this.call("getEntriesData", &[])?;
    if !php::array_key_exists(&[&Value::from("integrity"), &entries_data])?.is_truthy() {
        return Ok(Value::from(PhpArray::new()));
    }
    entries_data.item(&Value::from("integrity"))
}

/// `reset()`.
fn reset(this: &Value, _: &[Value]) -> Outcome {
    this.set("returnedFiles", Value::from(PhpArray::new()))?;
    Ok(Value::Null)
}

/// `getEntryFiles()`.
fn get_entry_files(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let key = &args[1];
    this.call("validateEntryName", &[entry_name])?;
    let entries_data = this.call("getEntriesData", &[])?;
    let entry_data = match entries_data
        .item(&Value::from("entrypoints"))?
        .item(entry_name)?
    {
        Value::Null => Value::from(PhpArray::new()),
        value => value,
    };
    if !entry_data.has_item(key)? {
        return Ok(Value::from(PhpArray::new()));
    }
    let entry_files = entry_data.item(key)?;
    let new_files = php::array_values(&[&php::array_diff(&[
        &entry_files,
        &this.get("returnedFiles")?,
    ])?])?;
    this.set(
        "returnedFiles",
        php::array_merge(&[&this.get("returnedFiles")?, &new_files])?,
    )?;
    Ok(new_files)
}

/// `validateEntryName()`.
fn validate_entry_name(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let entries_data = this.call("getEntriesData", &[])?;
    if !entries_data
        .item(&Value::from("entrypoints"))?
        .has_item(entry_name)?
        && this.get("strictMode")?.is_truthy()
    {
        let without_extension = php::substr(&[
            entry_name,
            &Value::from(0),
            &php::strrpos(&[entry_name, &Value::from(".")])?,
        ])?;
        if entries_data
            .item(&Value::from("entrypoints"))?
            .has_item(&without_extension)?
        {
            return Err(php::exception(
                r"Symfony\WebpackEncoreBundle\Exception\EntrypointNotFoundException",
                &[&php::sprintf(&[
                    &Value::from(
                        "Could not find the entry \"%s\". Try \"%s\" instead (without the extension).",
                    ),
                    entry_name,
                    &without_extension,
                ])?],
            )?);
        }
        return Err(php::exception(
            r"Symfony\WebpackEncoreBundle\Exception\EntrypointNotFoundException",
            &[&php::sprintf(&[
                &Value::from("Could not find the entry \"%s\" in \"%s\". Found: %s."),
                entry_name,
                &this.get("entrypointJsonPath")?,
                &php::implode(&[
                    &Value::from(", "),
                    &php::array_keys(&[&entries_data.item(&Value::from("entrypoints"))?])?,
                ])?,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `getEntriesData()`.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
fn get_entries_data(this: &Value, _: &[Value]) -> Outcome {
    let mut cached = Value::Null;
    if !this.get("entriesData")?.is_null() {
        return this.get("entriesData");
    }
    if this.get("cache")?.is_truthy() {
        cached = this
            .get("cache")?
            .call("getItem", &[&this.get("cacheKey")?])?;
        if cached.call("isHit", &[])?.is_truthy() {
            return Ok({
                this.set("entriesData", cached.call("get", &[])?)?;
                this.get("entriesData")?
            });
        }
    }
    if php::str_starts_with(&[&this.get("entrypointJsonPath")?, &Value::from("http")])?.is_truthy()
    {
        if this.get("httpClient")?.is_null()
            && !php::class_exists(&[&Value::from(r"Symfony\Component\HttpClient\HttpClient")])?
                .is_truthy()
        {
            return Err(php::exception(
                "LogicException",
                &[&php::sprintf(&[
                    &Value::from(
                        "You cannot fetch the entrypoints file from URL \"%s\" as the HttpClient \
                 component is not installed. Try running \"composer require \
                 symfony/http-client\".",
                    ),
                    &this.get("entrypointJsonPath")?,
                ])?],
            )?);
        }
        let http_client = match this.get("httpClient")? {
            Value::Null => call_static(r"Symfony\Component\HttpClient\HttpClient", "create", &[])?,
            value => value,
        };
        let response = http_client.call(
            "request",
            &[&Value::from("GET"), &this.get("entrypointJsonPath")?],
        )?;
        if !same(&Value::from(200), &response.call("getStatusCode", &[])?) {
            if !this.get("strictMode")?.is_truthy() {
                return Ok(Value::from(PhpArray::new()));
            }
            return Err(php::exception(
                "InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from(
                        "Could not find the entrypoints file from URL \"%s\": the HTTP request failed \
                 with status code %d.",
                    ),
                    &this.get("entrypointJsonPath")?,
                    &response.call("getStatusCode", &[])?,
                ])?],
            )?);
        }
        this.set("entriesData", response.call("toArray", &[])?)?;
    } else if !php::file_exists(&[&this.get("entrypointJsonPath")?])?.is_truthy() {
        if !this.get("strictMode")?.is_truthy() {
            return Ok(Value::from(PhpArray::new()));
        }
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from(
                    "Could not find the entrypoints file from Webpack: the file \"%s\" does not \
                 exist.",
                ),
                &this.get("entrypointJsonPath")?,
            ])?],
        )?);
    } else {
        this.set(
            "entriesData",
            php::json_decode(&[
                &php::file_get_contents(&[&this.get("entrypointJsonPath")?])?,
                &Value::from(true),
            ])?,
        )?;
    }
    if this.get("entriesData")?.is_null() {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("There was a problem JSON decoding the \"%s\" file"),
                &this.get("entrypointJsonPath")?,
            ])?],
        )?);
    }
    if !this
        .get("entriesData")?
        .has_item(&Value::from("entrypoints"))?
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("Could not find an \"entrypoints\" key in the \"%s\" file"),
                &this.get("entrypointJsonPath")?,
            ])?],
        )?);
    }
    if !cached.is_null() {
        this.get("cache")?.call(
            "save",
            &[&cached.call("set", &[&this.get("entriesData")?])?],
        )?;
    }
    this.get("entriesData")
}

/// `entryExists()`.
fn entry_exists(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let entries_data = this.call("getEntriesData", &[])?;
    Ok(Value::from(
        entries_data
            .item(&Value::from("entrypoints"))?
            .has_item(entry_name)?,
    ))
}
