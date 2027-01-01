//! The configuration `lexik_jwt_authentication`.
//!
//! Upstream: lexik/jwt-authentication-bundle DependencyInjection/Configuration.php

use php2rs_compatibility_tools::value::{PhpArray, Value, php_array};
use symfony_config::Error;
use symfony_config::definition::builder::node_builder::BuilderParent;
use symfony_config::definition::builder::{NodeBuilder, TreeBuilder};

/// `getConfigTreeBuilder()`.
pub fn tree() -> Result<TreeBuilder, Error> {
    let tree = TreeBuilder::new("lexik_jwt_authentication")?;
    let root = tree.get_root_node().add_defaults_if_not_set().children();
    root.scalar_node("public_key")?.default_null()?;
    root.array_node("additional_public_keys", None)?
        .scalar_prototype()?;
    root.scalar_node("secret_key")?.default_null()?;
    root.scalar_node("pass_phrase")?.default_value("")?;
    root.scalar_node("token_ttl")?.default_value(3600)?;
    root.boolean_node("allow_no_expiration")?.default_false()?;
    root.scalar_node("clock_skew")?.default_value(0)?;
    let encoder = root
        .array_node("encoder", None)?
        .add_defaults_if_not_set()
        .children();
    encoder
        .scalar_node("service")?
        .default_value("lexik_jwt_authentication.encoder.lcobucci")?;
    encoder
        .scalar_node("signature_algorithm")?
        .default_value("RS256")?
        .cannot_be_empty()?;
    root.scalar_node("user_id_claim")?
        .default_value("username")?
        .cannot_be_empty()?;
    add_extractors(&root)?;
    root.scalar_node("remove_token_from_body_when_cookies_used")?
        .default_value(true)?;
    add_cookies(&root)?;
    let api = root
        .array_node("api_platform", None)?
        .can_be_enabled(None)?
        .children();
    for name in ["check_path", "username_path", "password_path"] {
        api.scalar_node(name)?.default_null()?;
    }
    add_issuance(&root)?;
    add_verification(&root)?;
    root.array_node("blocklist_token", None)?
        .add_defaults_if_not_set()
        .can_be_enabled(None)?
        .children()
        .scalar_node("cache")?
        .default_value("cache.app")?;
    Ok(tree)
}

/// `getTokenExtractorsNode()`.
fn add_extractors<P: BuilderParent>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let extractors = root
        .array_node("token_extractors", None)?
        .add_defaults_if_not_set()
        .children();
    let header = extractors
        .array_node("authorization_header", None)?
        .add_defaults_if_not_set()
        .can_be_disabled(None)?
        .children();
    header.scalar_node("prefix")?.default_value("Bearer")?;
    header.scalar_node("name")?.default_value("Authorization")?;
    for (section, name) in [("cookie", "BEARER"), ("query_parameter", "bearer")] {
        extractors
            .array_node(section, None)?
            .add_defaults_if_not_set()
            .can_be_enabled(None)?
            .children()
            .scalar_node("name")?
            .default_value(name)?;
    }
    extractors
        .array_node("split_cookie", None)?
        .can_be_enabled(None)?
        .children()
        .array_node("cookies", None)?
        .scalar_prototype()?;
    Ok(())
}

fn add_cookies<P: BuilderParent>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let cookie = root
        .array_node("set_cookies", None)?
        .fix_xml_config("set_cookie", None)
        .normalize_keys(false)
        .use_attribute_as_key("name", true)
        .array_prototype()?
        .children();
    cookie.scalar_node("lifetime")?.default_null()?;
    cookie
        .enum_node("samesite")?
        .values(["none", "lax", "strict"].map(Value::from).to_vec())?
        .default_value("lax")?;
    cookie
        .scalar_node("path")?
        .default_value("/")?
        .cannot_be_empty()?;
    cookie.scalar_node("domain")?.default_null()?;
    cookie.scalar_node("secure")?.default_value(true)?;
    cookie.scalar_node("httpOnly")?.default_value(true)?;
    cookie.scalar_node("partitioned")?.default_value(false)?;
    cookie.array_node("split", None)?.scalar_prototype()?;
    Ok(())
}

fn add_issuance<P: BuilderParent>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let issuance = root
        .array_node("access_token_issuance", None)?
        .fix_xml_config("access_token_issuance", None)
        .can_be_enabled(None)?
        .children();
    let signature = issuance
        .array_node("signature", None)?
        .fix_xml_config("signature", None)
        .add_defaults_if_not_set()
        .children();
    for name in ["algorithm", "key"] {
        signature.scalar_node(name)?.is_required()?;
    }
    let encryption = issuance
        .array_node("encryption", None)?
        .fix_xml_config("encryption", None)
        .can_be_enabled(None)?
        .children();
    for name in ["key_encryption_algorithm", "content_encryption_algorithm"] {
        encryption
            .scalar_node(name)?
            .is_required()?
            .cannot_be_empty()?;
    }
    encryption.scalar_node("key")?.is_required()?;
    Ok(())
}

fn add_verification<P: BuilderParent>(root: &NodeBuilder<P>) -> Result<(), Error> {
    let verification = root
        .array_node("access_token_verification", None)?
        .fix_xml_config("access_token_verification", None)
        .can_be_enabled(None)?
        .children();
    let signature = verification
        .array_node("signature", None)?
        .fix_xml_config("signature", None)
        .add_defaults_if_not_set()
        .children();
    add_list(&signature, "header_checkers", php_array![])?;
    add_list(
        &signature,
        "claim_checkers",
        php_array![
            "exp_with_clock_skew",
            "iat_with_clock_skew",
            "nbf_with_clock_skew"
        ],
    )?;
    add_list(&signature, "mandatory_claims", php_array![])?;
    add_required_list(&signature, "allowed_algorithms")?;
    signature.scalar_node("keyset")?.is_required()?;
    let encryption = verification
        .array_node("encryption", None)?
        .fix_xml_config("encryption", None)
        .can_be_enabled(None)?
        .children();
    encryption
        .boolean_node("continue_on_decryption_failure")?
        .default_false()?;
    add_list(
        &encryption,
        "header_checkers",
        php_array![
            "iat_with_clock_skew",
            "nbf_with_clock_skew",
            "exp_with_clock_skew"
        ],
    )?;
    add_required_list(&encryption, "allowed_key_encryption_algorithms")?;
    add_required_list(&encryption, "allowed_content_encryption_algorithms")?;
    encryption.scalar_node("keyset")?.is_required()?;
    Ok(())
}

/// A list of texts that is `default` when it is not set.
fn add_list<P: BuilderParent>(
    section: &NodeBuilder<P>,
    name: &str,
    default: PhpArray,
) -> Result<(), Error> {
    let list = section.array_node(name, None)?.fix_xml_config(name, None);
    list.scalar_prototype()?;
    list.default_value(default)?;
    Ok(())
}

/// A list of one or more texts.
fn add_required_list<P: BuilderParent>(section: &NodeBuilder<P>, name: &str) -> Result<(), Error> {
    let list = section.array_node(name, None)?.fix_xml_config(name, None);
    list.scalar_prototype()?;
    list.requires_at_least_one_element();
    Ok(())
}
