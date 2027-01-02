//! The parts of league/uri and league/uri-components that Payum uses.
//!
//! The behaviour is recorded from PHP (`tests/vectors/uris.json`).
//!
//! Upstream: none

use php_class::prelude::*;
use php2rs_compatibility_tools::intl::idn::{
    IDNA_NONTRANSITIONAL_TO_ASCII, INTL_IDNA_VARIANT_UTS46, idn_to_ascii,
};
use php2rs_compatibility_tools::value::url::{
    self, QueryEncoding, Url, http_build_query_with, rawurldecode, rawurlencode,
};
use php2rs_compatibility_tools::value::{PhpString, Thrown};

/// The characters of a path that are not encoded, after the letters and the digits.
const PATH: &[u8] = b"_-.~!$&'()*+,;=:@/";
/// Those of a fragment.
const FRAGMENT: &[u8] = b"_-.~!$&'()*+,;=:@/?";

fn syntax_error(message: String) -> Thrown {
    Thrown::new(r"League\Uri\Exceptions\SyntaxError", message, 0)
}

/// `Http::new($uri)`, in its parts.
fn parse(uri: &str) -> Outcome<Url> {
    let scheme = uri.split(':').next().unwrap_or_default();
    if uri[scheme.len()..].starts_with(":///") {
        return Err(syntax_error(format!(
            "The uri `{uri}` is invalid for the `{scheme}` scheme."
        )));
    }
    let mut parts = url::parse_url(uri.as_bytes()).ok_or_else(|| {
        syntax_error(format!(
            "The URI port is outside the established TCP and UDP port ranges: {uri}"
        ))
    })?;
    if let Some(scheme) = &mut parts.scheme {
        scheme.make_ascii_lowercase();
        if matches!(
            (scheme.as_slice(), parts.port),
            (b"http", Some(80)) | (b"https", Some(443))
        ) {
            parts.port = None;
        }
    }
    if let Some(host) = &mut parts.host {
        *host = ascii_host(host)?;
    }
    parts.path = parts.path.map(|path| encode(&path, PATH));
    parts.fragment = parts.fragment.map(|fragment| encode(&fragment, FRAGMENT));
    Ok(parts)
}

/// The host in small letters, in Punycode when it is an international one.
fn ascii_host(host: &[u8]) -> Outcome<Vec<u8>> {
    if host.is_ascii() {
        return Ok(host.to_ascii_lowercase());
    }
    idn_to_ascii(host, IDNA_NONTRANSITIONAL_TO_ASCII, INTL_IDNA_VARIANT_UTS46)?
        .into_domain()
        .map(String::into_bytes)
        .ok_or_else(|| {
            let host = String::from_utf8_lossy(host);
            syntax_error(format!("The host `{host}` is invalid."))
        })
}

/// Encodes the bytes that are not letters, digits or `allowed`; `%XX` stays.
fn encode(text: &[u8], allowed: &[u8]) -> Vec<u8> {
    let mut encoded = Vec::with_capacity(text.len());
    for (index, &byte) in text.iter().enumerate() {
        let is_encoded = byte == b'%'
            && text
                .get(index + 1..index + 3)
                .is_some_and(|code| code.iter().all(u8::is_ascii_hexdigit));
        if is_encoded || byte.is_ascii_alphanumeric() || allowed.contains(&byte) {
            encoded.push(byte);
        } else {
            encoded.extend(rawurlencode(&[byte]));
        }
    }
    encoded
}

/// `(string) $uri`.
fn build(parts: &Url) -> Vec<u8> {
    let mut uri = Vec::new();
    if let Some(scheme) = &parts.scheme {
        uri.extend_from_slice(scheme);
        uri.push(b':');
    }
    if let Some(host) = &parts.host {
        uri.extend_from_slice(b"//");
        if let Some(user) = &parts.user {
            uri.extend_from_slice(user);
            if let Some(pass) = &parts.pass {
                uri.push(b':');
                uri.extend_from_slice(pass);
            }
            uri.push(b'@');
        }
        uri.extend_from_slice(host);
        if let Some(port) = parts.port {
            uri.extend_from_slice(format!(":{port}").as_bytes());
        }
    }
    uri.extend(parts.path.iter().flatten());
    for (mark, part) in [(b'?', &parts.query), (b'#', &parts.fragment)] {
        if let Some(part) = part {
            uri.push(mark);
            uri.extend_from_slice(part);
        }
    }
    uri
}

/// `Query::fromUri($uri)->withoutEmptyPairs()->parameters()`: as `parse_str()`, but the names
/// keep their dots and spaces, and `+` is not a space.
fn parameters(query: &[u8]) -> Outcome<Value> {
    let mut parameters = Value::from(PhpArray::new());
    for pair in query.split(|&byte| byte == b'&') {
        let mut parts = pair.splitn(2, |&byte| byte == b'=');
        let name = rawurldecode(parts.next().unwrap_or_default());
        let value = rawurldecode(parts.next().unwrap_or_default());
        if !name.is_empty() && !value.is_empty() {
            let path = name_path(&name);
            php::assign(&mut parameters, &path, PhpString::from(value).into())?;
        }
    }
    Ok(parameters)
}

/// The keys in `name[key][]`; `None` is the next free key.
fn name_path(name: &[u8]) -> Vec<Option<Value>> {
    let text = |bytes: &[u8]| Some(Value::from(PhpString::from(bytes.to_vec())));
    let open = name.iter().position(|&byte| byte == b'[').unwrap_or(0);
    if open == 0 || !name[open..].contains(&b']') {
        return vec![text(name)];
    }
    let mut path = vec![text(&name[..open])];
    let mut rest = &name[open..];
    while rest.first() == Some(&b'[')
        && let Some(close) = rest.iter().position(|&byte| byte == b']')
    {
        let key = &rest[1..close];
        path.push((!key.is_empty()).then(|| text(key)).flatten());
        rest = &rest[close + 1..];
    }
    path
}

/// The address with the parameters of `query`, which replace its own ones of the same name.
///
/// # Errors
///
/// The `SyntaxError` of league/uri for an address that is not correct.
pub fn with_query(uri: &str, query: &PhpArray) -> Outcome {
    let mut parts = parse(uri)?;
    let own = parameters(parts.query.as_deref().unwrap_or_default())?;
    let all = php::array_replace(&[&own, &query.clone().into()])?;
    let all = all.as_array().cloned().unwrap_or_default();
    parts.query =
        http_build_query_with(&all, b"&", QueryEncoding::Rfc3986).filter(|query| !query.is_empty());
    Ok(PhpString::from(build(&parts)).into())
}

/// The path of the address, decoded.
///
/// # Errors
///
/// The `SyntaxError` of league/uri for an address that is not correct.
pub fn decoded_path(uri: &str) -> Outcome<Vec<u8>> {
    Ok(rawurldecode(&parse(uri)?.path.unwrap_or_default()))
}
