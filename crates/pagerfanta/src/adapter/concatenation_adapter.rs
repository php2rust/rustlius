//! `ConcatenationAdapter`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Adapter/ConcatenationAdapter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Adapter\ConcatenationAdapter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Adapter\CountableAdapterInterface",
            r"Pagerfanta\Adapter\OffsetAdapterInterface",
        ])
        .property("protected array $adapters")
        .property("protected ?array $adaptersNbResultsCache = null")
        .method("__construct(array $adapters)", constructor)
        .method("getNbResults(): int", get_nb_results)
        .method("getSlice(int $offset, int $length): iterable", get_slice)
        .method(
            "protected refreshAdaptersNbResults(): void",
            refresh_adapters_nb_results,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let adapters = &args[0];
    for (_, adapter) in adapters.pairs()? {
        if !adapter.is_a(r"Pagerfanta\Adapter\AdapterInterface") {
            return Err(php::exception(
                r"Pagerfanta\Exception\InvalidArgumentException",
                &[&php::sprintf(&[
                    &Value::from(
                        "The $adapters argument of the %s constructor expects all items to be an \
                 instance of %s.",
                    ),
                    &Value::from(r"Pagerfanta\Adapter\ConcatenationAdapter"),
                    &Value::from(r"Pagerfanta\Adapter\AdapterInterface"),
                ])?],
            )?);
        }
    }
    this.set("adapters", adapters.clone())?;
    Ok(Value::Null)
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    if this.get("adaptersNbResultsCache")?.is_null() {
        this.call("refreshAdaptersNbResults", &[])?;
    }
    php::array_sum(&[&this.get("adaptersNbResultsCache")?])
}

/// `getSlice()`.
fn get_slice(this: &Value, args: &[Value]) -> Outcome {
    let offset = &args[0];
    let length = &args[1];
    if this.get("adaptersNbResultsCache")?.is_null() {
        this.call("refreshAdaptersNbResults", &[])?;
    }
    let mut slice = Value::from(PhpArray::new());
    let mut previous_adapters_nb_results_sum = Value::from(0);
    let request_first_index = offset.clone();
    let request_last_index = ops::sub(&ops::add(offset, length)?, &Value::from(1))?;
    for (index, adapter) in this.get("adapters")?.pairs()? {
        let adapter_nb_results = this.get("adaptersNbResultsCache")?.item(&index)?;
        let adapter_first_index = previous_adapters_nb_results_sum.clone();
        let adapter_last_index = ops::sub(
            &ops::add(&adapter_first_index, &adapter_nb_results)?,
            &Value::from(1),
        )?;
        previous_adapters_nb_results_sum =
            ops::add(&previous_adapters_nb_results_sum, &adapter_nb_results)?;
        if ops::less(&adapter_last_index, &request_first_index) {
            continue;
        }
        if ops::less(&request_last_index, &adapter_first_index) {
            break;
        }
        let mut fetch_offset = ops::sub(&request_first_index, &adapter_first_index)?;
        let mut fetch_length = length.clone();
        if ops::less(&fetch_offset, &Value::from(0)) {
            fetch_length = ops::add(&fetch_length, &fetch_offset)?;
            fetch_offset = Value::from(0);
        }
        if ops::less(
            &adapter_nb_results,
            &ops::add(&fetch_offset, &fetch_length)?,
        ) {
            fetch_length = ops::sub(&adapter_nb_results, &fetch_offset)?;
        }
        if !ops::less(&Value::from(0), &fetch_length) {
            continue;
        }
        let fetch_slice = adapter.call("getSlice", &[&fetch_offset, &fetch_length])?;
        for (_, item) in fetch_slice.pairs()? {
            php::assign(&mut slice, &[None], item.clone())?;
        }
    }
    Ok(slice)
}

/// `refreshAdaptersNbResults()`.
fn refresh_adapters_nb_results(this: &Value, _: &[Value]) -> Outcome {
    if this.get("adaptersNbResultsCache")?.is_null() {
        this.set("adaptersNbResultsCache", Value::from(PhpArray::new()))?;
    }
    for (index, adapter) in this.get("adapters")?.pairs()? {
        this.assign_item(
            "adaptersNbResultsCache",
            &[Some(index.clone())],
            adapter.call("getNbResults", &[])?,
        )?;
    }
    Ok(Value::Null)
}
