# Rules for this repository

- Read [PLAN.md](PLAN.md) first.
- Match the behaviour of sylius/sylius 2.3.6. Expected results in the tests come
  from PHP (`oracle`), not from memory.
- The `//! Upstream:` line of a module names the PHP file that it ports.
- One crate for each PHP package or bundle.
- Use the ported Symfony, Doctrine and Twig packages as the original uses the
  PHP packages. Correct a defect of a port in the repository of that port, with
  a test there.
- Do not translate `paragonie/halite` and `paragonie/hidden-string` (MPL-2.0)
  or `behat/transliterator` (Artistic-1.0). Write the documented file format of
  Halite with a Rust library.
- Do not port the sending of telemetry. Do not add the logo of Sylius, and do
  not use the name Sylius for the product. Sylius Plus is not in the scope.
- Name each new source package in `NOTICE` and put its licence in `licenses`.
- Style: the Google Rust style guide, as lints in `Cargo.toml`. Format with
  `cargo +nightly fmt --all`. `cargo clippy --all-targets -- -D warnings` must
  pass.
- No code, configuration or templates in string constants: use real files.
- One binary for the integration tests of a crate.
- Never commit binary files or the secrets of a shop.
- There is no CI. Run the checks before a merge.
