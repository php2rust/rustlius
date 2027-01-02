<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# rustlius

A shop platform in Rust: an unofficial port of
[sylius/sylius](https://github.com/Sylius/Sylius) 2.3.6. It uses the ported
[Symfony](https://github.com/php2rust/symfony--symfony-rs),
[Doctrine](https://github.com/php2rust/doctrine--orm-rs) and
[Twig](https://github.com/php2rust/twigphp--Twig-rs) packages of php2rust, with
the ported Kernel, its bundles and its service container.

**Unofficial.** Based on Sylius, but not affiliated with, or endorsed by, the
makers of Sylius. Sylius is a trademark of its owner. This project does not use
its logo.

## State

The port is not ready for a shop. The Kernel starts with all bundles, and the
database, the entities, the repositories and the logic of the shop are there.
The pages for products, the cart, the checkout and the account of a customer
work, with payment by Payum and with the mails of an order. The administration
works too. There is no API yet, and no console commands for example data.
[PLAN.md](PLAN.md) has the phases and what is ready. [DIFFERENCES.md](DIFFERENCES.md) has what is not
the same as in PHP on purpose.

The program never sends data of a shop to the makers of Sylius: the telemetry
of Sylius is not ported.

## Layout

| Folder | Contents |
| --- | --- |
| `crates/kernel` | The application: the bundles, their configuration, the class registry |
| `crates/core`, `crates/order`, `crates/product`, ... | The components of the shop, one crate for each PHP package |
| `crates/*-bundle` | The bundles, one crate for each PHP package |
| `crates/flysystem`, `crates/pagerfanta`, `crates/doctrine-extensions`, ... | Libraries that the shop needs and that had no Rust port |
| `crates/class`, `crates/symfony`, `crates/orm-object` | How translated PHP classes work with the ported packages |
| `oracle` | The programs that record the expected results with PHP |
| `compare` | The program that sends the same requests to the PHP shop and to the port, and compares the answers |

## Tests

```sh
cargo test -p php2rs-shop-kernel --test integration
```

The expected results come from the original with PHP. Most tests of the kernel
need this record and a database; the tests name the environment variables
(`SHOP_ROOT`, `SHOP_RECORD`, ...) in `crates/kernel/tests/common.rs`.

## Licence

MIT, as the original: [LICENSE](LICENSE). [NOTICE](NOTICE) names the other
packages that parts of this port come from, and `licenses` has their licences.
