//! `Pagerfanta`.
//!
//! Upstream: pagerfanta/pagerfanta/lib/Core/Pagerfanta.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Pagerfanta\Pagerfanta";

/// Registers the class.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Pagerfanta\PagerfantaInterface",
            r"Pagerfanta\OffsetPagerInterface",
            "JsonSerializable",
            "Traversable",
            "IteratorAggregate",
            "Countable",
            r"Pagerfanta\PagerInterface",
            r"Pagerfanta\CountablePagerInterface",
        ])
        .import(&[
            "Generator",
            r"Pagerfanta\Adapter\AdapterInterface",
            r"Pagerfanta\Position\PagePosition",
            "Traversable",
        ])
        .property("private bool $allowOutOfRangePages = false")
        .property("private bool $normalizeOutOfRangePages = false")
        .property("private int $maxPerPage = 10")
        .property("private int $currentPage = 1")
        .property("private ?int $nbResults = null")
        .property("private ?int $maxNbPages = null")
        .property("private ?iterable $currentPageResults = null")
        .property("private readonly AdapterInterface $adapter")
        .method("__construct(AdapterInterface $adapter)", constructor)
        .method(
            "static createForCurrentPageWithMaxPerPage(\
                 AdapterInterface $adapter, int $currentPage, int $maxPerPage): self",
            create_for_current_page_with_max_per_page,
        )
        .getter("getAdapter(): AdapterInterface", "adapter")
        .method(
            "setAllowOutOfRangePages(bool $allowOutOfRangePages): PagerfantaInterface",
            set_allow_out_of_range_pages,
        )
        .getter("getAllowOutOfRangePages(): bool", "allowOutOfRangePages")
        .method(
            "setNormalizeOutOfRangePages(bool $normalizeOutOfRangePages): PagerfantaInterface",
            set_normalize_out_of_range_pages,
        )
        .getter(
            "getNormalizeOutOfRangePages(): bool",
            "normalizeOutOfRangePages",
        )
        .method(
            "setMaxPerPage(int $maxPerPage): PagerfantaInterface",
            set_max_per_page,
        )
        .method(
            "private filterMaxPerPage(int $maxPerPage): void",
            filter_max_per_page,
        )
        .method(
            "private checkMaxPerPage(int $maxPerPage): void",
            check_max_per_page,
        )
        .method(
            "private resetForMaxPerPageChange(): void",
            reset_for_max_per_page_change,
        )
        .getter("getMaxPerPage(): int", "maxPerPage")
        .method(
            "setCurrentPage(int $currentPage): PagerfantaInterface",
            set_current_page,
        )
        .method(
            "private filterCurrentPage(int $currentPage): int",
            filter_current_page,
        )
        .method(
            "private checkCurrentPage(int $currentPage): void",
            check_current_page,
        )
        .method(
            "private filterOutOfRangeCurrentPage(int $currentPage): int",
            filter_out_of_range_current_page,
        )
        .method(
            "private notAllowedCurrentPageOutOfRange(int $currentPage): bool",
            not_allowed_current_page_out_of_range,
        )
        .method(
            "private currentPageOutOfRange(int $currentPage): bool",
            current_page_out_of_range,
        )
        .method(
            "private normalizeOutOfRangeCurrentPage(int $currentPage): int",
            normalize_out_of_range_current_page,
        )
        .method(
            "private resetForCurrentPageChange(): void",
            reset_for_current_page_change,
        )
        .getter("getCurrentPage(): int", "currentPage")
        .method(
            "getCurrentPageResults(): iterable",
            get_current_page_results,
        )
        .method(
            "private getCurrentPageResultsFromAdapter(): iterable",
            get_current_page_results_from_adapter,
        )
        .method(
            "private calculateOffsetForCurrentPageResults(): int",
            calculate_offset_for_current_page_results,
        )
        .method(
            "getCurrentPageOffsetStart(): int",
            get_current_page_offset_start,
        )
        .method(
            "getCurrentPageOffsetEnd(): int",
            get_current_page_offset_end,
        )
        .method("getNbResults(): int", get_nb_results)
        .method("getNbPages(): int", get_nb_pages)
        .method("private calculateNbPages(): int", calculate_nb_pages)
        .method("private minimumNbPages(): int", minimum_nb_pages)
        .method(
            "setMaxNbPages(int $maxNbPages): PagerfantaInterface",
            set_max_nb_pages,
        )
        .method("resetMaxNbPages(): PagerfantaInterface", reset_max_nb_pages)
        .method("haveToPaginate(): bool", have_to_paginate)
        .method("hasPreviousPage(): bool", has_previous_page)
        .method("getPreviousPage(): int", get_previous_page)
        .method("getPreviousPosition(): PagePosition", get_previous_position)
        .method("hasNextPage(): bool", has_next_page)
        .method("getNextPage(): int", get_next_page)
        .method("getNextPosition(): PagePosition", get_next_position)
        .method("count(): int", count)
        .method("getIterator(): Traversable", get_iterator)
        .method("jsonSerialize(): array", json_serialize)
        .method(
            "getPageNumberForItemAtPosition(int $position): int",
            get_page_number_for_item_at_position,
        )
        .method("autoPagingIterator(): Generator", auto_paging_iterator)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("adapter", args[0].clone())?;
    Ok(Value::Null)
}

/// `createForCurrentPageWithMaxPerPage()`.
fn create_for_current_page_with_max_per_page(_: &Value, args: &[Value]) -> Outcome {
    let adapter = &args[0];
    let current_page = &args[1];
    let max_per_page = &args[2];
    let pagerfanta = construct(r"Pagerfanta\Pagerfanta", &[adapter])?;
    pagerfanta.call("setMaxPerPage", &[max_per_page])?;
    pagerfanta.call("setCurrentPage", &[current_page])?;
    Ok(pagerfanta)
}

/// `setAllowOutOfRangePages()`.
fn set_allow_out_of_range_pages(this: &Value, args: &[Value]) -> Outcome {
    let allow_out_of_range_pages = &args[0];
    this.set("allowOutOfRangePages", allow_out_of_range_pages.clone())?;
    Ok(this.clone())
}

/// `setNormalizeOutOfRangePages()`.
fn set_normalize_out_of_range_pages(this: &Value, args: &[Value]) -> Outcome {
    let normalize_out_of_range_pages = &args[0];
    this.set(
        "normalizeOutOfRangePages",
        normalize_out_of_range_pages.clone(),
    )?;
    Ok(this.clone())
}

/// `setMaxPerPage()`.
fn set_max_per_page(this: &Value, args: &[Value]) -> Outcome {
    let max_per_page = &args[0];
    this.call("filterMaxPerPage", &[max_per_page])?;
    this.set("maxPerPage", max_per_page.clone())?;
    this.call("resetForMaxPerPageChange", &[])?;
    this.call("filterOutOfRangeCurrentPage", &[&this.get("currentPage")?])?;
    Ok(this.clone())
}

/// `filterMaxPerPage()`.
fn filter_max_per_page(this: &Value, args: &[Value]) -> Outcome {
    let max_per_page = &args[0];
    this.call("checkMaxPerPage", &[max_per_page])?;
    Ok(Value::Null)
}

/// `checkMaxPerPage()`.
fn check_max_per_page(_: &Value, args: &[Value]) -> Outcome {
    let max_per_page = &args[0];
    if ops::less(max_per_page, &Value::from(1)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\LessThan1MaxPerPageException",
            &[],
        )?);
    }
    Ok(Value::Null)
}

/// `resetForMaxPerPageChange()`.
fn reset_for_max_per_page_change(this: &Value, _: &[Value]) -> Outcome {
    this.set("currentPageResults", Value::Null)?;
    Ok(Value::Null)
}

/// `setCurrentPage()`.
fn set_current_page(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    this.set(
        "currentPage",
        this.call("filterCurrentPage", &[current_page])?,
    )?;
    this.call("resetForCurrentPageChange", &[])?;
    Ok(this.clone())
}

/// `filterCurrentPage()`.
fn filter_current_page(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    this.call("checkCurrentPage", &[current_page])?;
    this.call("filterOutOfRangeCurrentPage", &[current_page])
}

/// `checkCurrentPage()`.
fn check_current_page(_: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    if ops::less(current_page, &Value::from(1)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\LessThan1CurrentPageException",
            &[],
        )?);
    }
    Ok(Value::Null)
}

/// `filterOutOfRangeCurrentPage()`.
fn filter_out_of_range_current_page(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    if this
        .call("notAllowedCurrentPageOutOfRange", &[current_page])?
        .is_truthy()
    {
        return this.call("normalizeOutOfRangeCurrentPage", &[current_page]);
    }
    Ok(current_page.clone())
}

/// `notAllowedCurrentPageOutOfRange()`.
fn not_allowed_current_page_out_of_range(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    Ok(Value::from(
        !this.call("getAllowOutOfRangePages", &[])?.is_truthy()
            && this
                .call("currentPageOutOfRange", &[current_page])?
                .is_truthy(),
    ))
}

/// `currentPageOutOfRange()`.
fn current_page_out_of_range(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    Ok(Value::from(
        ops::less(&Value::from(1), current_page)
            && ops::less(&this.call("getNbPages", &[])?, current_page),
    ))
}

/// `normalizeOutOfRangeCurrentPage()`.
fn normalize_out_of_range_current_page(this: &Value, args: &[Value]) -> Outcome {
    let current_page = &args[0];
    if this.call("getNormalizeOutOfRangePages", &[])?.is_truthy() {
        return this.call("getNbPages", &[]);
    }
    Err(php::exception(
        r"Pagerfanta\Exception\OutOfRangeCurrentPageException",
        &[&php::sprintf(&[
            &Value::from("Page \"%d\" does not exist. The currentPage must be inferior to \"%d\""),
            current_page,
            &this.call("getNbPages", &[])?,
        ])?],
    )?)
}

/// `resetForCurrentPageChange()`.
fn reset_for_current_page_change(this: &Value, _: &[Value]) -> Outcome {
    this.set("currentPageResults", Value::Null)?;
    Ok(Value::Null)
}

/// `getCurrentPageResults()`.
fn get_current_page_results(this: &Value, _: &[Value]) -> Outcome {
    Ok({
        if this.get("currentPageResults")?.is_null() {
            this.set(
                "currentPageResults",
                this.call("getCurrentPageResultsFromAdapter", &[])?,
            )?;
        }
        this.get("currentPageResults")?
    })
}

/// `getCurrentPageResultsFromAdapter()`.
fn get_current_page_results_from_adapter(this: &Value, _: &[Value]) -> Outcome {
    let offset = this.call("calculateOffsetForCurrentPageResults", &[])?;
    let length = this.call("getMaxPerPage", &[])?;
    this.call("getAdapter", &[])?
        .call("getSlice", &[&offset, &length])
}

/// `calculateOffsetForCurrentPageResults()`.
fn calculate_offset_for_current_page_results(this: &Value, _: &[Value]) -> Outcome {
    ops::mul(
        &ops::sub(&this.call("getCurrentPage", &[])?, &Value::from(1))?,
        &this.call("getMaxPerPage", &[])?,
    )
}

/// `getCurrentPageOffsetStart()`.
fn get_current_page_offset_start(this: &Value, _: &[Value]) -> Outcome {
    Ok(if same(&Value::from(0), &this.call("getNbResults", &[])?) {
        Value::from(0)
    } else {
        ops::add(
            &this.call("calculateOffsetForCurrentPageResults", &[])?,
            &Value::from(1),
        )?
    })
}

/// `getCurrentPageOffsetEnd()`.
fn get_current_page_offset_end(this: &Value, _: &[Value]) -> Outcome {
    Ok(if this.call("hasNextPage", &[])?.is_truthy() {
        ops::mul(
            &this.call("getCurrentPage", &[])?,
            &this.call("getMaxPerPage", &[])?,
        )?
    } else {
        this.call("getNbResults", &[])?
    })
}

/// `getNbResults()`.
fn get_nb_results(this: &Value, _: &[Value]) -> Outcome {
    Ok({
        if this.get("nbResults")?.is_null() {
            this.set(
                "nbResults",
                this.call("getAdapter", &[])?.call("getNbResults", &[])?,
            )?;
        }
        this.get("nbResults")?
    })
}

/// `getNbPages()`.
fn get_nb_pages(this: &Value, _: &[Value]) -> Outcome {
    let nb_pages = this.call("calculateNbPages", &[])?;
    if same(&Value::from(0), &nb_pages) {
        return this.call("minimumNbPages", &[]);
    }
    if !this.get("maxNbPages")?.is_null() && ops::less(&this.get("maxNbPages")?, &nb_pages) {
        return this.get("maxNbPages");
    }
    Ok(nb_pages)
}

/// `calculateNbPages()`.
fn calculate_nb_pages(this: &Value, _: &[Value]) -> Outcome {
    Ok(php::intval(&php::ceil(&[&ops::div(
        &this.call("getNbResults", &[])?,
        &this.call("getMaxPerPage", &[])?,
    )?])?))
}

/// `minimumNbPages()`.
fn minimum_nb_pages(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(1))
}

/// `setMaxNbPages()`.
fn set_max_nb_pages(this: &Value, args: &[Value]) -> Outcome {
    let max_nb_pages = &args[0];
    if ops::less(max_nb_pages, &Value::from(1)) {
        return Err(php::exception(
            r"Pagerfanta\Exception\LessThan1MaxPagesException",
            &[],
        )?);
    }
    this.set("maxNbPages", max_nb_pages.clone())?;
    Ok(this.clone())
}

/// `resetMaxNbPages()`.
fn reset_max_nb_pages(this: &Value, _: &[Value]) -> Outcome {
    this.set("maxNbPages", Value::Null)?;
    Ok(this.clone())
}

/// `haveToPaginate()`.
fn have_to_paginate(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &this.get("maxPerPage")?,
        &this.call("getNbResults", &[])?,
    )))
}

/// `hasPreviousPage()`.
fn has_previous_page(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &Value::from(1),
        &this.get("currentPage")?,
    )))
}

/// `getPreviousPage()`.
fn get_previous_page(this: &Value, _: &[Value]) -> Outcome {
    if !this.call("hasPreviousPage", &[])?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\LogicException",
            &[&Value::from("There is no previous page.")],
        )?);
    }
    ops::sub(&this.get("currentPage")?, &Value::from(1))
}

/// `getPreviousPosition()`.
fn get_previous_position(this: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Pagerfanta\Position\PagePosition",
        &[&this.call("getPreviousPage", &[])?],
    )
}

/// `hasNextPage()`.
fn has_next_page(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(ops::less(
        &this.get("currentPage")?,
        &this.call("getNbPages", &[])?,
    )))
}

/// `getNextPage()`.
fn get_next_page(this: &Value, _: &[Value]) -> Outcome {
    if !this.call("hasNextPage", &[])?.is_truthy() {
        return Err(php::exception(
            r"Pagerfanta\Exception\LogicException",
            &[&Value::from("There is no next page.")],
        )?);
    }
    ops::add(&this.get("currentPage")?, &Value::from(1))
}

/// `getNextPosition()`.
fn get_next_position(this: &Value, _: &[Value]) -> Outcome {
    construct(
        r"Pagerfanta\Position\PagePosition",
        &[&this.call("getNextPage", &[])?],
    )
}

/// `count()`.
fn count(this: &Value, _: &[Value]) -> Outcome {
    this.call("getNbResults", &[])
}

/// `getIterator()`.
fn get_iterator(this: &Value, _: &[Value]) -> Outcome {
    let results = this.call("getCurrentPageResults", &[])?;
    if results.is_a("Iterator") {
        return Ok(results);
    }
    if results.is_a("IteratorAggregate") {
        return results.call("getIterator", &[]);
    }
    if php::is_array(&[&results])?.is_truthy() {
        return construct("ArrayIterator", &[&results]);
    }
    Err(php::exception(
        r"Pagerfanta\Exception\InvalidArgumentException",
        &[&php::sprintf(&[
            &Value::from("Cannot create iterator with page results of type \"%s\"."),
            &php::get_debug_type(&[&results])?,
        ])?],
    )?)
}

/// `jsonSerialize()`.
fn json_serialize(this: &Value, _: &[Value]) -> Outcome {
    let results = this.call("getCurrentPageResults", &[])?;
    if results.is_a("Traversable") {
        return php::iterator_to_array(&[&results]);
    }
    Ok(results)
}

/// `getPageNumberForItemAtPosition()`.
fn get_page_number_for_item_at_position(this: &Value, args: &[Value]) -> Outcome {
    let position = &args[0];
    if ops::less(&this.call("getNbResults", &[])?, position) {
        return Err(php::exception(
            r"Pagerfanta\Exception\OutOfBoundsException",
            &[&php::sprintf(&[
                &Value::from("Item requested at position %d, but there are only %d items."),
                position,
                &this.call("getNbResults", &[])?,
            ])?],
        )?);
    }
    Ok(php::intval(&php::ceil(&[&ops::div(
        position,
        &this.call("getMaxPerPage", &[])?,
    )?])?))
}

/// `autoPagingIterator()`.
fn auto_paging_iterator(this: &Value, _: &[Value]) -> Outcome {
    let mut items = Vec::new();
    loop {
        let page = this.call("getCurrentPageResults", &[])?;
        items.extend(page.pairs()?.into_iter().map(|(_, item)| item));
        if !this.call("hasNextPage", &[])?.is_truthy() {
            return Ok(PhpArray::list(items).into());
        }
        this.call("setCurrentPage", &[&this.call("getNextPage", &[])?])?;
    }
}
