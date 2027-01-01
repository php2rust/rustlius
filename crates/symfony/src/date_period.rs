//! `new DatePeriod(...)`.
//!
//! Upstream: none

use php_class::prelude::*;
use php_class::service::register_constructor;
use php2rs_compatibility_tools::date::object::thrown;
use php2rs_compatibility_tools::date::period::{DatePeriod, PeriodEnd};

/// Registers the constructor.
pub fn declare() {
    register_constructor(DatePeriod::CLASS, date_period);
}

/// `__construct($start, $interval, $end or $recurrences, $options)`.
fn date_period(arguments: &[Value]) -> Outcome {
    let [start, interval, end, options @ ..] = arguments else {
        return Err(wrong_arguments());
    };
    let end = match end {
        Value::Int(recurrences) => PeriodEnd::Recurrences(*recurrences),
        end => PeriodEnd::Date(end.clone()),
    };
    let options = options.first().map_or(0, Value::int);
    DatePeriod::from_values(start, interval, &end, options)
        .ok_or_else(wrong_arguments)?
        .map(Value::new_object)
        .map_err(|error| thrown(&error))
}

fn wrong_arguments() -> Thrown {
    let message = "DatePeriod::__construct() accepts (DateTimeInterface, DateInterval, int [, \
                   int]), or (DateTimeInterface, DateInterval, DateTime [, int]), or (string \
                   [, int]) as arguments";
    Thrown::new("TypeError", message, 0)
}
