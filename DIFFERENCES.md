# Differences from PHP

What the port does not do in the same way, on purpose.

## Database migrations

- On PostgreSQL, PHP never finds the index `IDX_TELEMETRY_ORDER_STATS`, because
  the database gives its name in lower case. So `down` does not delete the
  index, and the next `up` stops with an error. The port compares the names
  without case: `down` deletes the index, and `up` makes it again.
- On PostgreSQL, `doctrine:migrations:diff` of PHP stops with the error `The
  namespace with name "public" already exists` (doctrine/migrations 3.10 with
  DBAL 4.6). The port makes the migration.
- The migrations of the shop are inside the program. To make a new one, give
  the option `--namespace` with a namespace that has a folder.
- `doctrine:migrations:status` does not show the driver class, and the output
  with `-vv` does not show the memory of PHP.

## Encryption of payment settings

- `crates/halite` reads and writes the messages and key files of Halite 5.
  Messages of Halite 4 and earlier get the error `Invalid version tag`. Sylius
  2 always uses Halite 5.

## Doctrine extensions

- The extensions read their settings from the XML mapping only, not from PHP
  attributes.
- The tree with a closure table and the tree with a materialized path are not
  ported. Sylius uses the nested set.
- `NestedTreeRepository` has the functions that read a tree. Those that change
  or repair it (`moveUp()`, `removeFromTree()`, `reorder()`, `verify()`,
  `recover()`) are not ported. Sylius does not use them.
- `getPrevSiblings()` of a top entity stops with an error in PHP (`Method name
  must be a string`). The port gives no entities, as `getNextSiblings()` does.
- `SortableListener` forgets its data when the services are reset
  (`kernel.reset`). In PHP a worker that handles many messages keeps the last
  position of a list, which can be wrong for the next message.

## Queries

- A wrong call of the query builder gives its error when the query is made, and
  not at the call.
- Pagination with a cursor is not ported.
- A query without `ORDER BY` has the order that the database gives. MySQL can
  give another order after its statistics change.

## Files

- Streams, the file system of several file systems (`MountManager`) and
  addresses of files of Flysystem are not ported.

## Slugs

- `behat/transliterator` has the Artistic licence 1.0 and is not ported. The
  crate `deunicode` gives the ASCII letters. The slugs of 48 texts in many
  languages are the same as in PHP. Some rare characters differ, such as 21 of
  the first 1,025 Chinese characters (`价` gives `jia` and not `jie`).

## Access rules

- `Voter` skips an attribute that is not a text. PHP does the same when
  `supports()` stops with a `TypeError`.
- `new Session()` needs a storage. The session of a request comes from the
  session factory of the kernel.
- `getAccessDecision()` of `AbstractController` does not work, because there is
  no object of `AccessDecision` for code in PHP style. Use `isGranted()`.

## PHP code as Rust

- A PHP method that is a generator (`yield`) gives the list of its values. It
  runs to its end at the call, and not step by step.
- A listener gets the event and its name, but not the dispatcher as a third
  argument.
- `new NumberFormatter()` has the methods `format()`, `formatCurrency()`,
  `getPattern()`, `getErrorCode()` and `getErrorMessage()`. It does not take a
  pattern (`PATTERN_DECIMAL`), and a formatter without an error gives the code
  0, where PHP can give a warning of ICU (-127).

- `stream()` of `AbstractController` makes the full text of the page first and
  sends it then. PHP sends each part when it is ready.
- A query builder that did not come from `createQueryBuilder()` of a repository
  or of an entity manager gives an error for `getEntityManager()`.

## Shop pages

- The pages do not have the logo of Sylius.
- The port does not send telemetry.

## Payment

- Payum has no storage for Propel, Laminas and Zend, no bridge for Guzzle, no
  encryption with Defuse and no tokens of plain PHP. The gateways, actions,
  extensions, tokens and the storages for files and Doctrine are ported.
- PHP looks for an installed HTTP package. The port always uses the HTTP client
  and the PSR-17 factory of Symfony's recipes. A gateway can give its own
  `payum.http_client`.
- A model that is kept with `FilesystemStorage` must declare the property of
  its identifier. PHP adds the property to the object and says that this is
  deprecated.
- The deprecation notices of the controllers of PayumBundle are not given.

## Administration

- The notifications do not say that a new version of Sylius is available. To
  know it, PHP sends the host name of the shop, the locale and the browser of
  the administrator to the makers of Sylius. The port never sends them.
