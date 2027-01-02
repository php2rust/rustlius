//! The lists of the currencies, recorded by `oracle/record_currencies.php`.
//!
//! Upstream: none

use php_class::prelude::*;

/// The object as the recorder writes it.
fn fields(currency: &Value) -> Outcome {
    let getters = ["getName", "getAlpha3", "getNumeric", "getExp", "getCountry"];
    let mut fields = vec![php::get_class(&[currency])?];
    for getter in getters {
        fields.push(currency.call(getter, &[])?);
    }
    Ok(PhpArray::list(fields).into())
}

fn ask(class: &str, method: &str, argument: &Value) -> Outcome {
    let list = construct(class, &[])?;
    let arguments: &[&Value] = if argument.is_null() { &[] } else { &[argument] };
    let result = list.call(method, arguments)?;
    match &result {
        Value::Object(_) => fields(&result),
        _ if method == "getAll" => php::md5(&[&php::json_encode(&[&result])?]),
        _ => Ok(result),
    }
}

#[test]
fn the_lists_answer_as_in_php() {
    payum::declare();
    let recorded: Value = include_str!("vectors/currencies.json").into();
    let recorded = php::json_decode(&[&recorded, &true.into()]).unwrap();
    let calls = recorded.pairs().unwrap().into_iter().map(|(_, call)| call);

    let differences: Vec<(Value, Value)> = calls
        .filter_map(|call| {
            let part = |index: i64| call.item(&index.into()).unwrap();
            let (class, method) = (part(0).text().unwrap(), part(1).text().unwrap());
            let found = ask(&class, &method, &part(2)).unwrap_or_else(|thrown| {
                let message = thrown.message.to_string_lossy().into_owned();
                php_array![thrown.class.clone(), message, thrown.code].into()
            });
            (!same(&found, &part(3))).then_some((call, found))
        })
        .collect();

    assert!(differences.is_empty(), "{differences:?}");
}
