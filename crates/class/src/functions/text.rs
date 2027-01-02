//! Functions of PHP for texts, numbers and lists.
//!
//! Upstream: none

use std::cmp::Ordering;

use php2rs_compatibility_tools::hash::{self, Output};
use php2rs_compatibility_tools::regex::Pcre;
use php2rs_compatibility_tools::value::html::{
    Doctype, InvalidUtf8, Quotes, htmlentities_once, htmlspecialchars_once_with,
    htmlspecialchars_with,
};
use php2rs_compatibility_tools::value::json::{self, EncodeFailure, JsonError};
use php2rs_compatibility_tools::value::numeric::{self, RoundingMode};
use php2rs_compatibility_tools::value::{
    Key, PhpArray, PhpString, Thrown, Value, base64, error_handler, functions, ops, random,
    string as strings, url,
};
use symfony_config::php as config;
use symfony_form::php as form;

use super::{argument, array, length};
use crate::{Outcome, Php, php};

fn bytes(arguments: &[&Value], index: usize) -> Outcome<PhpString> {
    ops::to_string(argument(arguments, index))
}

fn text(bytes: impl Into<Vec<u8>>) -> Value {
    PhpString::from(bytes.into()).into()
}

/// `strnatcasecmp()`.
pub fn strnatcasecmp(arguments: &[&Value]) -> Outcome {
    let [first, second] = [bytes(arguments, 0)?, bytes(arguments, 1)?];
    let order = strings::strnatcasecmp(first.as_bytes(), second.as_bytes());
    Ok((order as i64).into())
}

/// `strcasecmp()`: the difference of the first bytes that are not the same, else -1, 0 or 1 for the
/// length.
pub fn strcasecmp(arguments: &[&Value]) -> Outcome {
    let [first, second] = [bytes(arguments, 0)?, bytes(arguments, 1)?]
        .map(|text| text.as_bytes().to_ascii_lowercase());
    let different = first.iter().zip(&second).find(|(a, b)| a != b);
    let order = different.map_or_else(
        || first.len().cmp(&second.len()) as i64,
        |(a, b)| i64::from(*a) - i64::from(*b),
    );
    Ok(order.into())
}

/// `parse_url($url, \PHP_URL_PATH)`, the only component that the shop reads:
/// the path, null when there is none, or false for a wrong address.
pub fn parse_url(arguments: &[&Value]) -> Outcome {
    /// `PHP_URL_PATH`.
    const PATH: i64 = 5;
    if ops::to_int(argument(arguments, 1)) != PATH {
        let message = "parse_url() is only there for the path of an address.";
        return Err(Thrown::new("LogicException", message, 0));
    }
    Ok(match url::parse_url(bytes(arguments, 0)?.as_bytes()) {
        Some(url) => url.path.map_or(Value::Null, text),
        None => false.into(),
    })
}

/// `ltrim()`.
pub fn ltrim(arguments: &[&Value]) -> Outcome {
    functions::ltrim(argument(arguments, 0), arguments.get(1).copied()).map(Value::from)
}

/// `rtrim()`.
pub fn rtrim(arguments: &[&Value]) -> Outcome {
    functions::rtrim(argument(arguments, 0), arguments.get(1).copied()).map(Value::from)
}

/// `strtolower()`.
pub fn strtolower(arguments: &[&Value]) -> Outcome {
    functions::strtolower(argument(arguments, 0)).map(Value::from)
}

/// `mb_strtoupper()`.
pub fn mb_strtoupper(arguments: &[&Value]) -> Outcome {
    Ok(argument(arguments, 0).text()?.to_uppercase().into())
}

/// `mb_strtolower()`.
pub fn mb_strtolower(arguments: &[&Value]) -> Outcome {
    Ok(argument(arguments, 0).text()?.to_lowercase().into())
}

/// `mb_strpos()` from the start.
pub fn mb_strpos(arguments: &[&Value]) -> Outcome {
    let subject = argument(arguments, 0).text()?;
    let position = subject.find(&argument(arguments, 1).text()?);
    Ok(position.map_or_else(
        || false.into(),
        |position| length(subject[..position].chars().count()),
    ))
}

/// PHP's error for an offset outside of the text.
fn outside(function: &str) -> Thrown {
    let message =
        format!("{function}(): Argument #3 ($offset) must be contained in argument #1 ($haystack)");
    Thrown::new("ValueError", message, 0)
}

/// The position of an offset, which counts from the end when it is negative;
/// `None` outside of a text of `size` bytes.
fn offset_in(size: usize, offset: i64) -> Option<usize> {
    let distance = usize::try_from(offset.unsigned_abs()).ok()?;
    if offset < 0 {
        size.checked_sub(distance)
    } else {
        Some(distance).filter(|start| *start <= size)
    }
}

/// The first position of `needle` from the offset on.
fn first_position(function: &str, subject: &[u8], needle: &[u8], offset: i64) -> Outcome {
    let start = offset_in(subject.len(), offset).ok_or_else(|| outside(function))?;
    let position = (start..=subject.len()).find(|&at| subject[at..].starts_with(needle));
    Ok(position.map_or_else(|| false.into(), length))
}

/// `strpos()`.
pub fn strpos(arguments: &[&Value]) -> Outcome {
    let (subject, needle) = (bytes(arguments, 0)?, bytes(arguments, 1)?);
    let offset = argument(arguments, 2).int();
    first_position("strpos", subject.as_bytes(), needle.as_bytes(), offset)
}

/// `parse_url($url, PHP_URL_PATH)`.
pub fn url_path(arguments: &[&Value]) -> Outcome {
    let address = ops::to_string(argument(arguments, 0))?;
    Ok(url::parse_url(address.as_bytes()).map_or_else(
        || false.into(),
        |parts| {
            parts
                .path
                .map_or(Value::Null, |path| PhpString::from(path).into())
        },
    ))
}

/// `mb_substr()`.
pub fn mb_substr(arguments: &[&Value]) -> Outcome {
    let subject = argument(arguments, 0).text()?;
    let count = i64::try_from(subject.chars().count()).unwrap_or(i64::MAX);
    let position = |at: i64| {
        if at < 0 {
            (count + at).max(0)
        } else {
            at.min(count)
        }
    };
    let start = position(ops::to_int(argument(arguments, 1)));
    let end = match argument(arguments, 2) {
        Value::Null => count,
        size => match ops::to_int(size) {
            size if size < 0 => (count + size).max(start),
            size => start.saturating_add(size).min(count),
        },
    };
    let index = |at: i64| usize::try_from(at).unwrap_or(0);
    let part: String = subject
        .chars()
        .skip(index(start))
        .take(index(end - start))
        .collect();
    Ok(part.into())
}

/// `explode()`.
pub fn explode(arguments: &[&Value]) -> Outcome {
    let separator = bytes(arguments, 0)?;
    if separator.is_empty() {
        let message = "explode(): Argument #1 ($separator) must not be empty";
        return Err(Thrown::new("ValueError", message, 0));
    }
    let subject = bytes(arguments, 1)?;
    let limit = match argument(arguments, 2) {
        Value::Null => i64::MAX,
        limit => ops::to_int(limit),
    };
    let most = usize::try_from(limit.max(1)).unwrap_or(usize::MAX);
    let mut parts: Vec<Value> = Vec::new();
    let mut rest = subject.as_bytes();
    while limit < 0 || parts.len() + 1 < most {
        let separator = separator.as_bytes();
        let found = rest
            .windows(separator.len())
            .position(|window| window == separator);
        let Some(at) = found else { break };
        parts.push(text(&rest[..at]));
        rest = &rest[at + separator.len()..];
    }
    parts.push(text(rest));
    if limit < 0 {
        let left_out = usize::try_from(limit.unsigned_abs()).unwrap_or(usize::MAX);
        parts.truncate(parts.len().saturating_sub(left_out));
    }
    Ok(PhpArray::list(parts).into())
}

fn pattern(arguments: &[&Value]) -> Outcome<Pcre> {
    let pattern = bytes(arguments, 0)?;
    Pcre::new(pattern.as_bytes())
        .map_err(|error| Thrown::new("LogicException", error.to_string(), 0))
}

/// `preg_match()` without the groups: 1, 0 or `false`.
pub fn preg_match(arguments: &[&Value]) -> Outcome {
    let found = pattern(arguments)?.is_match(bytes(arguments, 1)?.as_bytes());
    Ok(found.map_or_else(|_| false.into(), |found| i64::from(found).into()))
}

/// `preg_match($pattern, $subject, $matches)`: `$matches` when there is a
/// match, and `null` when there is none.
pub fn preg_groups(arguments: &[&Value]) -> Outcome {
    let pattern = pattern(arguments)?;
    let subject = bytes(arguments, 1)?;
    let Ok(Some(found)) = pattern.captures_from(subject.as_bytes(), 0) else {
        return Ok(Value::Null);
    };
    let names = pattern.group_names();
    let last = found.iter().rposition(Option::is_some).unwrap_or_default();
    let mut groups = PhpArray::new();
    for (index, group) in found.iter().enumerate().take(last + 1) {
        let group = group.map_or_else(
            || text(""),
            |(from, to)| text(&subject.as_bytes()[from..to]),
        );
        if let Some(name) = names.get(index).copied().flatten() {
            groups.insert(Key::from(&*String::from_utf8_lossy(name)), group.clone());
        }
        groups.insert(Key::Int(i64::try_from(index).unwrap_or(i64::MAX)), group);
    }
    Ok(groups.into())
}

/// `preg_replace()` of one pattern in one text.
pub fn preg_replace(arguments: &[&Value]) -> Outcome {
    let replacement = bytes(arguments, 1)?;
    let subject = bytes(arguments, 2)?;
    let result = pattern(arguments)?.replace(subject.as_bytes(), replacement.as_bytes());
    Ok(result.map_or(Value::Null, text))
}

/// `preg_split($pattern, $subject, $limit, $flags)`.
pub fn preg_split(arguments: &[&Value]) -> Outcome {
    let number = |index: usize, default: i64| {
        let given = arguments.get(index).filter(|given| !given.is_null());
        given.map_or(default, |given| ops::to_int(given))
    };
    let (limit, flags) = (number(2, -1), number(3, 0));
    let subject = bytes(arguments, 1)?;
    let subject = subject.as_bytes();
    let Ok(found) = pattern(arguments)?.captures_all(subject) else {
        return Ok(false.into());
    };
    let mut parts = SplitParts {
        subject,
        flags,
        parts: Vec::new(),
    };
    // 0 and less mean that there is no limit.
    let mut left = if limit <= 0 { i64::MAX } else { limit };
    let mut start = 0;
    for groups in &found {
        if left <= 1 {
            break;
        }
        let Some(&Some((from, to))) = groups.first() else {
            continue;
        };
        if parts.add(start, from) {
            left -= 1;
        }
        if flags & PREG_SPLIT_DELIM_CAPTURE != 0 {
            let last = groups.iter().rposition(Option::is_some).unwrap_or_default();
            for group in &groups[1..=last] {
                match *group {
                    Some((from, to)) => parts.add(from, to),
                    None => parts.add_at(0, 0, -1),
                };
            }
        }
        start = to;
    }
    parts.add(start, subject.len());
    Ok(PhpArray::list(parts.parts).into())
}

const PREG_SPLIT_NO_EMPTY: i64 = 1;
const PREG_SPLIT_DELIM_CAPTURE: i64 = 2;
const PREG_SPLIT_OFFSET_CAPTURE: i64 = 4;

/// The parts that [`preg_split()`] finds.
struct SplitParts<'a> {
    subject: &'a [u8],
    flags: i64,
    parts: Vec<Value>,
}

impl SplitParts<'_> {
    /// Adds a part, and says whether it was added.
    fn add(&mut self, from: usize, to: usize) -> bool {
        self.add_at(from, to, i64::try_from(from).unwrap_or(i64::MAX))
    }

    /// The same with the offset that the program gets.
    fn add_at(&mut self, from: usize, to: usize, offset: i64) -> bool {
        if from == to && self.flags & PREG_SPLIT_NO_EMPTY != 0 {
            return false;
        }
        let part = text(&self.subject[from..to]);
        self.parts
            .push(if self.flags & PREG_SPLIT_OFFSET_CAPTURE == 0 {
                part
            } else {
                PhpArray::list([part, offset.into()]).into()
            });
        true
    }
}

/// `json_encode($value, $flags)`.
pub fn json_encode(arguments: &[&Value]) -> Outcome {
    let flags = arguments.get(1).map_or(0, |flags| ops::to_int(flags));
    let encoded =
        json::encode(argument(arguments, 0), flags, 512).map_err(|failure| match failure {
            EncodeFailure::Thrown(thrown) => thrown,
            EncodeFailure::Json { error, .. } => json_exception(error),
        })?;
    Ok(encoded.json.map_or_else(|| false.into(), Value::from))
}

fn json_exception(error: JsonError) -> Thrown {
    Thrown::new("JsonException", error.message(), error.code())
}

/// `json_decode($json, true, $depth, \JSON_THROW_ON_ERROR)`.
pub fn json_decode(arguments: &[&Value]) -> Outcome {
    let depth = arguments.get(2).map_or(512, |depth| ops::to_int(depth));
    json::decode_assoc(
        bytes(arguments, 0)?.as_bytes(),
        usize::try_from(depth).unwrap_or(512),
        false,
    )
    .map_err(json_exception)
}

/// The quotes that the flags `ENT_COMPAT` and `ENT_QUOTES` name.
const fn quotes(flags: i64) -> Quotes {
    match flags & 3 {
        0 => Quotes::None,
        2 => Quotes::Double,
        _ => Quotes::Both,
    }
}

/// `htmlspecialchars()` of UTF-8.
pub fn htmlspecialchars(arguments: &[&Value]) -> Outcome {
    // ENT_QUOTES | ENT_SUBSTITUTE | ENT_HTML401
    let flags = arguments.get(1).map_or(3 | 8, |flags| flags.int());
    let quotes = quotes(flags);
    let invalid = if flags & 4 != 0 {
        InvalidUtf8::Ignore
    } else if flags & 8 != 0 {
        InvalidUtf8::Substitute
    } else {
        InvalidUtf8::Empty
    };
    let doctype = if flags & 0x30 == 0 {
        Doctype::Html401
    } else {
        Doctype::Other
    };
    let encode = if arguments.get(3).is_none_or(|double| double.is_truthy()) {
        htmlspecialchars_with
    } else {
        htmlspecialchars_once_with
    };
    let html = bytes(arguments, 0)?;
    Ok(text(encode(html.as_bytes(), quotes, invalid, doctype)))
}

/// `strtr($text, $from, $to)` of single bytes.
pub fn strtr(arguments: &[&Value]) -> Outcome {
    let (from, to) = (bytes(arguments, 1)?, bytes(arguments, 2)?);
    let mut result = bytes(arguments, 0)?.as_bytes().to_vec();
    for byte in &mut result {
        let pairs = from.as_bytes().iter().zip(to.as_bytes());
        // The last pair of a byte wins, as in PHP.
        if let Some((_, other)) = pairs.rev().find(|(known, _)| *known == byte) {
            *byte = *other;
        }
    }
    Ok(text(result))
}

/// `base64_decode($text, $strict)`.
pub fn base64_decode(arguments: &[&Value]) -> Outcome {
    let encoded = bytes(arguments, 0)?;
    if !arguments.get(1).is_some_and(|strict| strict.is_truthy()) {
        return Ok(text(base64::decode(encoded.as_bytes())));
    }
    Ok(base64::decode_strict(encoded.as_bytes()).map_or_else(|| false.into(), text))
}

/// `array_slice($array, $offset, $length, $preserve_keys)`.
pub fn array_slice(arguments: &[&Value]) -> Outcome {
    let length = arguments.get(2).filter(|length| !length.is_null());
    functions::array_slice(
        argument(arguments, 0),
        ops::to_int(argument(arguments, 1)),
        length.map(|length| ops::to_int(length)),
        arguments.get(3).is_some_and(|keys| keys.is_truthy()),
    )
    .map(Value::from)
}

/// `str_pad()` with the types `STR_PAD_LEFT` (0) and `STR_PAD_RIGHT` (1).
pub fn str_pad(arguments: &[&Value]) -> Outcome {
    let text = ops::to_string(argument(arguments, 0))?;
    let length = usize::try_from(ops::to_int(argument(arguments, 1))).unwrap_or(0);
    let pad = match arguments.get(2) {
        Some(pad) => ops::to_string(pad)?,
        None => " ".into(),
    };
    let padding = pad
        .as_bytes()
        .iter()
        .copied()
        .cycle()
        .take(length.saturating_sub(text.len()));
    let on_the_left = arguments.get(3).is_some_and(|side| ops::to_int(side) == 0);
    let bytes: Vec<u8> = if on_the_left {
        padding.chain(text.as_bytes().iter().copied()).collect()
    } else {
        text.as_bytes().iter().copied().chain(padding).collect()
    };
    Ok(Value::String(bytes.into()))
}

/// `var_export($value, true)` of a scalar.
pub fn var_export(arguments: &[&Value]) -> Outcome {
    Ok(match argument(arguments, 0) {
        Value::Null => "NULL".into(),
        Value::Bool(value) => value.to_string().into(),
        Value::Float(value) => config::var_export_float(*value).into(),
        Value::String(value) => {
            let value = value.to_string_lossy();
            format!("'{}'", value.replace('\\', r"\\").replace('\'', r"\'")).into()
        }
        value => value.text()?.into(),
    })
}

/// `is_scalar()`.
pub fn is_scalar(arguments: &[&Value]) -> Outcome {
    let value = argument(arguments, 0);
    let scalar = matches!(
        value,
        Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::String(_)
    );
    Ok(scalar.into())
}

/// `gettype()`.
pub fn gettype(arguments: &[&Value]) -> Outcome {
    Ok(argument(arguments, 0).gettype().into())
}

/// `hash_hmac()`.
pub fn hash_hmac(arguments: &[&Value]) -> Outcome {
    let output = if argument(arguments, 3).is_truthy() {
        Output::Binary
    } else {
        Output::Hex
    };
    hash::hash_hmac(
        bytes(arguments, 0)?.as_bytes(),
        bytes(arguments, 1)?.as_bytes(),
        bytes(arguments, 2)?.as_bytes(),
        output,
    )
    .map(Value::from)
}

/// `hash_equals()`.
pub fn hash_equals(arguments: &[&Value]) -> Outcome {
    let [known, user] = [bytes(arguments, 0)?, bytes(arguments, 1)?];
    Ok(hash::hash_equals(known.as_bytes(), user.as_bytes()).into())
}

/// `base64_encode()`.
pub fn base64_encode(arguments: &[&Value]) -> Outcome {
    Ok(base64::encode(bytes(arguments, 0)?.as_bytes()).into())
}

/// `bin2hex()`.
pub fn bin2hex(arguments: &[&Value]) -> Outcome {
    Ok(text(url::bin2hex(bytes(arguments, 0)?.as_bytes())))
}

/// `ucfirst()`.
pub fn ucfirst(arguments: &[&Value]) -> Outcome {
    let value = ops::to_string(argument(arguments, 0))?;
    functions::ucfirst(&value.into()).map(Value::from)
}

/// `random_bytes()`.
pub fn random_bytes(arguments: &[&Value]) -> Outcome {
    random::random_bytes(ops::to_int(argument(arguments, 0))).map(text)
}

/// `rawurlencode($text)`.
pub fn rawurlencode(arguments: &[&Value]) -> Outcome {
    Ok(text(url::rawurlencode(bytes(arguments, 0)?.as_bytes())))
}

/// `rawurldecode()`.
pub fn rawurldecode(arguments: &[&Value]) -> Outcome {
    Ok(text(url::rawurldecode(bytes(arguments, 0)?.as_bytes())))
}

/// `floor()`.
pub fn floor(arguments: &[&Value]) -> Outcome {
    Ok(ops::to_float(argument(arguments, 0)).floor().into())
}

/// `ceil()`.
pub fn ceil(arguments: &[&Value]) -> Outcome {
    Ok(ops::to_float(argument(arguments, 0)).ceil().into())
}

/// `number_format()`.
pub fn number_format(arguments: &[&Value]) -> Outcome {
    let separator = |index: usize, default: &str| match argument(arguments, index) {
        Value::Null => Ok(default.to_owned()),
        separator => separator.text(),
    };
    let decimals = usize::try_from(ops::to_int(argument(arguments, 1))).unwrap_or(0);
    let number = ops::to_float(argument(arguments, 0));
    let [point, thousands] = [separator(2, ".")?, separator(3, ",")?];
    Ok(form::number_format(number, decimals, &point, &thousands).into())
}

/// `round()`.
pub fn round(arguments: &[&Value]) -> Outcome {
    let number = argument(arguments, 0);
    let precision = ops::to_int(argument(arguments, 1));
    let mode = match argument(arguments, 2) {
        Value::Null | Value::Int(1) => return functions::round(number, precision).map(Value::from),
        Value::Int(2) => RoundingMode::HalfTowardsZero,
        Value::Int(3) => RoundingMode::HalfEven,
        Value::Int(4) => RoundingMode::HalfOdd,
        _ => {
            let message = "round(): Argument #3 ($mode) must be a valid rounding mode";
            return Err(Thrown::new("ValueError", message, 0));
        }
    };
    Ok(numeric::round_with_mode(ops::to_float(number), precision, mode).into())
}

/// The values that `min()` and `max()` compare.
fn compared(arguments: &[&Value]) -> Vec<Value> {
    match arguments {
        [Value::Array(list)] => list.values().cloned().collect(),
        values => values.iter().map(|&value| value.clone()).collect(),
    }
}

fn extreme(arguments: &[&Value], wanted: Ordering) -> Outcome {
    compared(arguments)
        .into_iter()
        .reduce(|best, value| {
            let better = match wanted {
                Ordering::Less => ops::less(&value, &best),
                _ => ops::less(&best, &value),
            };
            if better { value } else { best }
        })
        .ok_or_else(|| {
            let message = "Argument #1 ($value) must contain at least one element";
            Thrown::new("ValueError", message, 0)
        })
}

/// `min()`.
pub fn min(arguments: &[&Value]) -> Outcome {
    extreme(arguments, Ordering::Less)
}

/// `max()`.
pub fn max(arguments: &[&Value]) -> Outcome {
    extreme(arguments, Ordering::Greater)
}

/// The first byte of a text that is not a number.
fn letter(value: &Value) -> Option<u8> {
    let Value::String(text) = value else {
        return None;
    };
    let first = *text.as_bytes().first()?;
    (!first.is_ascii_digit()).then_some(first)
}

/// `range()` of whole numbers or of letters, in steps of one.
pub fn range(arguments: &[&Value]) -> Outcome {
    if let [Some(from), Some(to)] = [0, 1].map(|index| letter(argument(arguments, index))) {
        let letters: Vec<u8> = if from <= to {
            (from..=to).collect()
        } else {
            (to..=from).rev().collect()
        };
        let letters = letters.into_iter().map(|letter| vec![letter].into());
        return Ok(PhpArray::list(letters.map(|letter: PhpString| letter.into())).into());
    }
    let [from, to] = [0, 1].map(|index| ops::to_int(argument(arguments, index)));
    let numbers: Vec<i64> = if from <= to {
        (from..=to).collect()
    } else {
        (to..=from).rev().collect()
    };
    Ok(PhpArray::list(numbers.into_iter().map(Value::from)).into())
}

/// `array_flip()`.
pub fn array_flip(arguments: &[&Value]) -> Outcome {
    let mut flipped = PhpArray::new();
    for (key, value) in array(arguments, 0).iter() {
        flipped.insert(php::key(value)?, key.to_value());
    }
    Ok(flipped.into())
}

/// `array_push()`: the number of elements after it.
pub fn array_push(list: &mut Value, arguments: &[&Value]) -> Outcome {
    for value in arguments {
        php::assign(list, &[None], (*value).clone())?;
    }
    php::count(&[&*list])
}

/// `array_pop()`.
pub fn array_pop(list: &mut Value, _: &[&Value]) -> Outcome {
    functions::array_pop(list)
}

/// `array_replace_recursive()` of two arrays.
pub fn array_replace_recursive(arguments: &[&Value]) -> Outcome {
    let [first, second] = [0, 1].map(|index| array(arguments, index));
    Ok(form::array_replace_recursive(&first, &second).into())
}

/// `trigger_error()`: a deprecation (16384) or a warning.
pub fn trigger_error(arguments: &[&Value]) -> Outcome {
    let message = argument(arguments, 0).text()?;
    match ops::to_int(argument(arguments, 1)) {
        16384 => symfony_deprecation_contracts::trigger_deprecation(b"", b"", message.as_bytes()),
        _ => error_handler::warning(message)?,
    }
    Ok(true.into())
}

/// `call_user_func()`.
pub fn call_user_func(arguments: &[&Value]) -> Outcome {
    let rest = arguments.get(1..).unwrap_or_default();
    match argument(arguments, 0) {
        Value::Array(pair) => {
            let parts: Vec<&Value> = pair.values().collect();
            argument(&parts, 0).call(&argument(&parts, 1).text()?, rest)
        }
        callable => callable.run(rest),
    }
}

/// `htmlentities($text)`.
pub fn htmlentities(arguments: &[&Value]) -> Outcome {
    let escaped = bytes(arguments, 0)?
        .as_bytes()
        .iter()
        .flat_map(|byte| match byte {
            b'&' => b"&amp;",
            byte => std::slice::from_ref(byte),
        })
        .copied()
        .collect::<Vec<_>>();
    let flags = arguments.get(1).map_or(3, |flags| flags.int());
    Ok(text(htmlentities_once(&escaped, quotes(flags))))
}

/// `strrpos($text, $needle)`.
pub fn strrpos(arguments: &[&Value]) -> Outcome {
    let (subject, needle) = (bytes(arguments, 0)?, bytes(arguments, 1)?);
    let (subject, needle) = (subject.as_bytes(), needle.as_bytes());
    let offset = argument(arguments, 2).int();
    let start = offset_in(subject.len(), offset).ok_or_else(|| outside("strrpos"))?;
    // With a negative offset the search goes from there to the start.
    let mut range = if offset < 0 {
        0..=start
    } else {
        start..=subject.len()
    };
    let position = range.rfind(|&at| subject[at..].starts_with(needle));
    Ok(position.map_or_else(|| false.into(), length))
}

/// `substr_count($text, $needle)`.
pub fn substr_count(arguments: &[&Value]) -> Outcome {
    let (subject, needle) = (bytes(arguments, 0)?, bytes(arguments, 1)?);
    let (subject, needle) = (subject.as_bytes(), needle.as_bytes());
    if needle.is_empty() {
        let message = "substr_count(): Argument #2 ($needle) must not be empty";
        return Err(Thrown::new("ValueError", message, 0));
    }
    let offset = argument(arguments, 2).int();
    let start = offset_in(subject.len(), offset).ok_or_else(|| outside("substr_count"))?;
    let mut rest = &subject[start..];
    if let Some(size) = arguments.get(3).filter(|size| !size.is_null()) {
        let size = size.int();
        let end = if size < 0 {
            offset_in(rest.len(), size)
        } else {
            usize::try_from(size).ok().filter(|end| *end <= rest.len())
        };
        let message =
            "substr_count(): Argument #4 ($length) must be contained in argument #1 ($haystack)";
        rest = &rest[..end.ok_or_else(|| Thrown::new("ValueError", message, 0))?];
    }
    let mut count = 0;
    while rest.len() >= needle.len() {
        if rest.starts_with(needle) {
            count += 1;
            rest = &rest[needle.len()..];
        } else {
            rest = &rest[1..];
        }
    }
    Ok(length(count))
}

/// `str_repeat()`.
pub fn str_repeat(arguments: &[&Value]) -> Outcome {
    let times = usize::try_from(ops::to_int(argument(arguments, 1))).map_err(|_| {
        Thrown::new(
            "ValueError",
            "str_repeat(): Argument #2 ($times) must be greater than or equal to 0",
            0,
        )
    })?;
    Ok(text(bytes(arguments, 0)?.as_bytes().repeat(times)))
}

/// `substr_replace($text, $replace, $offset, $length)` of a text.
pub fn substr_replace(arguments: &[&Value]) -> Outcome {
    let (subject, replace) = (bytes(arguments, 0)?, bytes(arguments, 1)?);
    let subject = subject.as_bytes();
    let (start, end) = super::window(
        subject.len(),
        argument(arguments, 2),
        argument(arguments, 3),
    );
    Ok(text(
        [&subject[..start], replace.as_bytes(), &subject[end..]].concat(),
    ))
}

/// `mb_strlen()`.
pub fn mb_strlen(arguments: &[&Value]) -> Outcome {
    Ok(length(argument(arguments, 0).text()?.chars().count()))
}

/// `addslashes()`.
pub fn addslashes(arguments: &[&Value]) -> Outcome {
    let mut escaped = Vec::new();
    for byte in bytes(arguments, 0)?.as_bytes() {
        match byte {
            0 => escaped.extend(b"\\0"),
            b'\'' | b'"' | b'\\' => escaped.extend([b'\\', *byte]),
            byte => escaped.push(*byte),
        }
    }
    Ok(text(escaped))
}

/// `stripos()`.
pub fn stripos(arguments: &[&Value]) -> Outcome {
    let lower = |index| bytes(arguments, index).map(|text| text.as_bytes().to_ascii_lowercase());
    let offset = argument(arguments, 2).int();
    first_position("stripos", &lower(0)?, &lower(1)?, offset)
}

/// `preg_replace_callback()` of one pattern in one text.
pub fn preg_replace_callback(arguments: &[&Value]) -> Outcome {
    let callback = argument(arguments, 1);
    let subject = bytes(arguments, 2)?;
    let mut thrown = None;
    // -1 is no limit.
    let limit = arguments.get(3).map_or(-1, |limit| limit.int());
    let mut left = usize::try_from(limit).unwrap_or(usize::MAX);
    let result = pattern(arguments)?.replace_callback(subject.as_bytes(), |groups| {
        if thrown.is_some() {
            return Vec::new();
        }
        if left == 0 {
            return groups[0].unwrap_or_default().to_vec();
        }
        left -= 1;
        let last = groups
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |last| last + 1);
        let groups = groups[..last]
            .iter()
            .map(|group| text(group.unwrap_or_default()));
        let groups = Value::from(PhpArray::list(groups));
        let replaced = call_user_func(&[callback, &groups]).and_then(|text| ops::to_string(&text));
        match replaced {
            Ok(text) => text.as_bytes().to_vec(),
            Err(error) => {
                thrown = Some(error);
                Vec::new()
            }
        }
    });
    match thrown {
        Some(thrown) => Err(thrown),
        None => Ok(result.map_or(Value::Null, text)),
    }
}

#[cfg(test)]
mod tests {
    use php2rs_compatibility_tools::value::{PhpArray, Value};
    use rstest::rstest;

    use crate::{Outcome, Php, php, same};

    #[rstest]
    fn round_has_the_modes_of_php(
        #[values(0, 1, 2, 3, 4)] number: i64,
        #[values(0, 1, 2, 3)] mode: i64,
    ) {
        let recorded: Value = include_str!("../../tests/data/round.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        let case = recorded.item(&(5 * mode + number).into()).unwrap();
        let part = |index: i64| case.item(&index.into()).unwrap();

        let found = php::round(&[&part(0), &part(1), &part(2)]).unwrap();

        assert_eq!(found, part(3));
    }

    /// A value of the recorded call, with the closure for its name.
    fn recorded_argument(value: &Value) -> Value {
        match value.text().ok().as_deref() {
            Some("@join") => php::closure(|arguments| {
                let json = arguments.iter().map(|value| php::json_encode(&[value]));
                let json = PhpArray::list(json.collect::<Outcome<Vec<_>>>()?);
                php::implode(&[&"-".into(), &json.into()])
            }),
            Some("@without_a") => php::closure(|arguments| {
                let arguments = PhpArray::list(arguments.iter().cloned());
                let joined = php::implode(&[&"-".into(), &arguments.into()])?;
                Ok((!joined.text()?.contains('a')).into())
            }),
            _ => value.clone(),
        }
    }

    /// The calls of `oracle/record_optional_arguments.php`.
    #[rstest]
    #[case::dirname("dirname", php::dirname)]
    #[case::array_filter("array_filter", php::array_filter)]
    #[case::array_keys("array_keys", php::array_keys)]
    #[case::array_map("array_map", php::array_map)]
    #[case::strpos("strpos", php::strpos)]
    #[case::array_unique("array_unique", php::array_unique)]
    #[case::htmlspecialchars("htmlspecialchars", php::htmlspecialchars)]
    fn optional_arguments_are_used(#[case] name: &str, #[case] function: fn(&[&Value]) -> Outcome) {
        let recorded: Value = include_str!("../../tests/data/optional_arguments.json").into();
        let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
        for (_, call) in recorded.pairs().unwrap() {
            let parts: Vec<Value> = call
                .pairs()
                .unwrap()
                .into_iter()
                .map(|(_, part)| part)
                .collect();
            let [called, arguments @ .., expected] = parts.as_slice() else {
                panic!("a call has a name and a result");
            };
            if called.text().unwrap() != name {
                continue;
            }
            let arguments: Vec<Value> = arguments.iter().map(recorded_argument).collect();
            let found = function(&arguments.iter().collect::<Vec<_>>()).unwrap_or_else(|thrown| {
                let class = thrown.class.as_str().into();
                let message = thrown.message.to_string_lossy().as_ref().into();
                PhpArray::list([class, message]).into()
            });
            assert!(same(&found, expected), "{call:?}: {found:?}");
        }
    }
}
