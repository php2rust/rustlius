//! `View`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/View/View.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\View\View";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[r"Pagerfanta\View\ViewInterface"])
        .import(&[
            r"Pagerfanta\PagerInterface",
            r"Pagerfanta\PagerfantaInterface",
        ])
        .property("protected PagerfantaInterface $pagerfanta")
        .property("protected ?int $currentPage = null")
        .property("protected ?int $nbPages = null")
        .property("protected ?int $proximity = null")
        .property("protected ?int $startPage = null")
        .property("protected ?int $endPage = null")
        .method(
            "supports(PagerfantaInterface|PagerInterface $pager): bool",
            supports,
        )
        .method(
            "protected initializePagerfanta(PagerfantaInterface $pagerfanta): void",
            initialize_pagerfanta,
        )
        .method(
            "protected initializeOptions(array $options): void",
            initialize_options,
        )
        .method(
            "protected getDefaultProximity(): int",
            get_default_proximity,
        )
        .method(
            "protected calculateStartAndEndPage(): void",
            calculate_start_and_end_page,
        )
        .method(
            "protected startPageUnderflow(int $startPage): bool",
            start_page_underflow,
        )
        .method(
            "protected endPageOverflow(int $endPage): bool",
            end_page_overflow,
        )
        .method(
            "protected calculateEndPageForStartPageUnderflow(int $startPage, int $endPage): int",
            calculate_end_page_for_start_page_underflow,
        )
        .method(
            "protected calculateStartPageForEndPageOverflow(int $startPage, int $endPage): int",
            calculate_start_page_for_end_page_overflow,
        )
        .method("protected toLast(int $n): int", to_last)
        .register();
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let pager = &args[0];
    Ok(Value::from(pager.is_a(r"Pagerfanta\PagerfantaInterface")))
}

/// `initializePagerfanta()`.
fn initialize_pagerfanta(this: &Value, args: &[Value]) -> Outcome {
    let pagerfanta = &args[0];
    this.set("pagerfanta", pagerfanta.clone())?;
    this.set("currentPage", pagerfanta.call("getCurrentPage", &[])?)?;
    this.set("nbPages", pagerfanta.call("getNbPages", &[])?)?;
    Ok(Value::Null)
}

/// `initializeOptions()`.
fn initialize_options(this: &Value, args: &[Value]) -> Outcome {
    let options = &args[0];
    this.set(
        "proximity",
        if options.has_item(&Value::from("proximity"))? {
            php::intval(&options.item(&Value::from("proximity"))?)
        } else {
            this.call("getDefaultProximity", &[])?
        },
    )?;
    Ok(Value::Null)
}

/// `getDefaultProximity()`.
fn get_default_proximity(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(2))
}

/// `calculateStartAndEndPage()`.
fn calculate_start_and_end_page(this: &Value, _: &[Value]) -> Outcome {
    let mut start_page = ops::sub(&this.get("currentPage")?, &this.get("proximity")?)?;
    let mut end_page = ops::add(&this.get("currentPage")?, &this.get("proximity")?)?;
    if this.call("startPageUnderflow", &[&start_page])?.is_truthy() {
        end_page = this.call(
            "calculateEndPageForStartPageUnderflow",
            &[&start_page, &end_page],
        )?;
        start_page = Value::from(1);
    }
    if this.call("endPageOverflow", &[&end_page])?.is_truthy() {
        start_page = this.call(
            "calculateStartPageForEndPageOverflow",
            &[&start_page, &end_page],
        )?;
        end_page = this.get("nbPages")?;
    }
    this.set("startPage", start_page.clone())?;
    this.set("endPage", end_page.clone())?;
    Ok(Value::Null)
}

/// `startPageUnderflow()`.
fn start_page_underflow(_: &Value, args: &[Value]) -> Outcome {
    let start_page = &args[0];
    Ok(Value::from(ops::less(start_page, &Value::from(1))))
}

/// `endPageOverflow()`.
fn end_page_overflow(this: &Value, args: &[Value]) -> Outcome {
    let end_page = &args[0];
    Ok(Value::from(ops::less(&this.get("nbPages")?, end_page)))
}

/// `calculateEndPageForStartPageUnderflow()`.
fn calculate_end_page_for_start_page_underflow(this: &Value, args: &[Value]) -> Outcome {
    let start_page = &args[0];
    let end_page = &args[1];
    php::min(&[
        &ops::add(end_page, &ops::sub(&Value::from(1), start_page)?)?,
        &this.get("nbPages")?,
    ])
}

/// `calculateStartPageForEndPageOverflow()`.
fn calculate_start_page_for_end_page_overflow(this: &Value, args: &[Value]) -> Outcome {
    let start_page = &args[0];
    let end_page = &args[1];
    php::max(&[
        &ops::sub(start_page, &ops::sub(end_page, &this.get("nbPages")?)?)?,
        &Value::from(1),
    ])
}

/// `toLast()`.
fn to_last(this: &Value, args: &[Value]) -> Outcome {
    let n = &args[0];
    ops::sub(
        &this.get("pagerfanta")?.call("getNbPages", &[])?,
        &ops::sub(n, &Value::from(1))?,
    )
}
