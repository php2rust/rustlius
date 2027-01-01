//! Compares the messages and the key files with those of Halite 5.1.4 and
//! 5.2.0 in PHP (`oracle/record_halite.php`).

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use halite::{EncryptionKey, Error, decrypt, encrypt};
use rstest::rstest;
use serde_json::{Value, json};

/// The result in the form of the recorder.
fn result(given: Result<&[u8], &Error>) -> Value {
    match given {
        Ok(bytes) => json!(hexadecimal(bytes)),
        Err(error) => json!([error.class(), error.to_string(), 0]),
    }
}

fn hexadecimal(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// What the recorder wrote.
fn recorded(case: &Value) -> &Value {
    case.get("gives").unwrap_or_else(|| &case["throws"])
}

#[expect(
    clippy::unwrap_used,
    reason = "recorded data that is wrong must stop the test"
)]
fn read(path: PathBuf) -> (EncryptionKey, Value) {
    let recorded: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let key = EncryptionKey::from_text(recorded["key"].as_str().unwrap().as_bytes());
    (key.unwrap(), recorded)
}

#[rstest]
fn reads_the_messages_of_php(#[files("tests/data/*.json")] path: PathBuf) {
    let (key, recorded) = read(path);
    let messages = recorded["messages"].as_array().unwrap();
    let texts: Vec<_> = messages
        .iter()
        .map(|case| decrypt(case["message"].as_str().unwrap().as_bytes(), &key))
        .map(|text| json!(hexadecimal(&text.unwrap())))
        .collect();
    let expected: Vec<_> = messages.iter().map(|case| case["text"].clone()).collect();
    assert_eq!(texts, expected);
}

#[rstest]
fn refuses_a_damaged_message(
    #[files("tests/data/*.json")] path: PathBuf,
    #[values(
        "empty",
        "short",
        "header_only",
        "no_text",
        "cut",
        "without_padding",
        "not_base64",
        "usual_base64",
        "new_line",
        "first_byte",
        "second_byte",
        "version",
        "minor_version_0",
        "minor_version_2",
        "salt",
        "nonce",
        "text",
        "mac"
    )]
    name: &str,
) {
    let (key, all) = read(path);
    let case = &all["damaged"][name];
    let given = decrypt(case["message"].as_str().unwrap().as_bytes(), &key);
    let given = result(given.as_ref().map(|text| text.as_slice()));
    assert_eq!(&given, recorded(case));
}

#[rstest]
fn reads_a_key_file(
    #[files("tests/data/*.json")] path: PathBuf,
    #[values(
        "good",
        "upper_case",
        "new_line",
        "empty",
        "short",
        "one_digit_less",
        "one_byte_less",
        "not_hexadecimal",
        "checksum",
        "minor_version_0",
        "minor_version_2",
        "version_4",
        "type",
        "key_of_31_bytes",
        "key_of_33_bytes"
    )]
    name: &str,
) {
    let (_, all) = read(path);
    let case = &all["files"][name];
    let given = EncryptionKey::from_text(case["file"].as_str().unwrap().as_bytes());
    let given = result(given.as_ref().map(|key| key.as_bytes().as_slice()));
    assert_eq!(&given, recorded(case));
}

#[rstest]
#[case::missing("missing", "/tmp/no/such.key")]
#[case::folder("folder", "/tmp")]
fn refuses_a_path_without_a_key(
    #[files("tests/data/*.json")] path: PathBuf,
    #[case] name: &str,
    #[case] file: &str,
) {
    let (_, all) = read(path);
    let error = EncryptionKey::load(file).unwrap_err();
    assert_eq!(&result(Err(&error)), recorded(&all["files"][name]));
}

#[test]
fn writes_the_key_file_of_php() {
    let (key, recorded) = read("tests/data/halite_5_2_0.json".into());
    assert_eq!(key.to_text().as_str(), recorded["key"]);
}

#[test]
fn reads_its_own_message() {
    let key = EncryptionKey::generate().unwrap();
    let message = encrypt(b"a secret", &key).unwrap();
    assert_eq!(
        decrypt(message.as_bytes(), &key).unwrap().as_slice(),
        b"a secret"
    );
}

#[test]
fn does_not_show_the_key() {
    let (key, _) = read("tests/data/halite_5_2_0.json".into());
    assert_eq!(format!("{key:?}"), "EncryptionKey { .. }");
}
