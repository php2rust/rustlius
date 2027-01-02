# Plan: port of Sylius 2.3.6 to Rust

Phase 1 is complete: the Kernel starts with the bundles of the shop, and its
compiled container is the same as in PHP. Known differences: the upgrade command
of API Platform (it rewrites PHP files) is not ported, and the lists of live
components stay empty until their classes exist.

Phase 2 is complete: entities, mappings, tables, migrations, the Doctrine
extensions, the repositories, the listeners and the encryption of payment
settings, on MySQL and PostgreSQL. 220 scenarios give the same database rows as
PHP on both databases. 134 of them insert, read, change and delete each of the
67 entities (`oracle/make_entity_scenarios.php`). The example data
(`sylius:fixtures:load`) is a part of a later phase.

Phase 3 is complete: 369 scenarios give the same results as PHP on both
databases. They cover carts, promotions, coupons, catalog promotions in
combinations, checkout, order states, taxes, shipping, accounts, reviews,
statistics, the access rules, the validation of all entities, the listeners of
the shop's own events, and the services that read the request, the session or
the signed-in user. The router works: the 222 routes that API Platform does not
make are the same as in PHP (`oracle/record_routes.php`). Its 304 routes come in
phase 7. Left for later phases: the listeners of kernel events and the Twig
functions (phase 4 compares them with real HTTP requests), and the payment
requests that need the gateways of Payum (phase 5).

Phase 4 is complete: the shop pages give the same HTML, cookies and redirects as
PHP. 151 requests in 8 flows cover the home page, categories, search, products,
reviews, the cart with its live components, registration, sign-in, passwords,
the address book and the error pages (`compare/flow.py`). The web server
(`serve`) frees all objects of a request when it ends: more requests add no
memory. The pages use the interpreter of Twig. Compiled templates, which are
faster, come in phase 8. The cart pages were a part of phase 5 before. Left for
phase 6: the forms, grids, menus and components of the administration.

Phase 5 is complete: a guest and a signed-in customer can order and pay. The
checkout, the offline payment with Payum, the payment requests (gateways with
`use_payum = 0`), the contact form and the mails give the same pages, database
rows and mails as PHP (`compare/flows`). Payum itself is a crate of its own,
with the gateways, tokens, storages and actions that an other payment plugin
needs. Left for phase 8: the four console commands of Payum.

Phase 6 is complete: an administrator can sign in, read each list and page,
and make, change and delete data. The pages, the live parts of the forms, the
search fields, the mails and the database rows are the same as in PHP
(`compare/flows/admin_*.py`). Left for phase 8: pictures in other sizes, and the
console commands for administrators.

## Goal

1. Find defects in the php2rust ports. This is the first
   application that uses the ported Kernel with its bundles and its service
   container.
2. Make it possible to move a client's Sylius shop to Rust quickly. Resources,
   grids, page hooks, services and entities must stay open for changes, as in
   PHP.

## Size

| Part | Lines of PHP, without tests |
|---|---:|
| Sylius components and bundles | about 155,000 |
| API Platform | about 75,000 |
| Gedmo extensions (only tree, sluggable, timestampable and loggable are necessary) | 33,000 |
| Sylius resource, grid, hooks, theme, mailer and fixtures bundles | about 53,000 |
| Payum, Imagine, KnpMenu, Flysystem, JWT, Pagerfanta | about 65,000 |

Bolt had 36,000 lines. Only the used parts of the libraries are necessary.

## Rules

- Licence: MIT. All libraries have MIT or BSD licences, except Halite
  (MPL-2.0). `crates/halite` is not a translation: it is written from the
  documents and the results of the program.
- Do not use the name or the logo of Sylius for the product. The README says
  that the port is based on Sylius and not affiliated with it.
- Do not port the telemetry, which sends data of the shop to the makers of
  Sylius.
- Not in the scope: Sylius Plus and the payment plugins of other companies.
- Libraries start as crates in this workspace. A library moves to its own
  repository when a second application needs it.

## Phases

Each phase ends with a comparison against the PHP shop, and with merged
corrections of the defects that it found in the ports.

1. **Kernel.** The ported Kernel starts with the Framework, Twig, Security and
   Doctrine bundles and the configuration files of Sylius. This phase has the
   largest risk, because nothing used this path before.
2. **Data.** All entities and XML mappings, the Gedmo extensions, migrations
   for MySQL and PostgreSQL. Check: the same schema, and the same database rows
   after the same changes.
3. **Shop logic.** Prices, taxes, shipping, promotions, stock, order states
   (Workflow). Check: recorded calculations of PHP.
4. **Shop pages.** Resource, grid and hook bundles, home page, categories,
   products, account.
5. **Cart and checkout.** Live components, addresses, shipping, payment with
   Payum (offline), mails.
6. **Administration.** 162 routes: lists, forms, dashboard.
7. **API.** API Platform with JSON-LD and OpenAPI, 304 routes, JWT sign-in.
8. **Console, example data, images, MIGRATING.md, speed and memory.**

## Checks

- Comparison programs for pages, forms with database rows, the API and the
  console, as for Bolt.
- rust-anything where it fits: public pages and the API.
- The 2,414 Behat scenarios of Sylius are the list of behaviour to cover.
