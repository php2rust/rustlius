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
- The key file with a wrong character stops the program with a
  `RangeException`, as in PHP.

## Doctrine extensions

- The extensions read their settings from the XML mapping only, not from PHP
  attributes.
- The tree with a closure table and the tree with a materialized path are not
  ported. Sylius uses the nested set.
- `StringInflector::nameToSlug()` and the sluggable extension do not change
  letters of other alphabets to Latin letters: the library of PHP
  (`behat/transliterator`) has the Artistic licence 1.0 and is not ported.

## Queries

- A wrong call of the query builder gives its error when the query is made, and
  not at the call.
- Pagination with a cursor is not ported.
- A query without `ORDER BY` has the order that the database gives. MySQL can
  give another order after its statistics change.

## Files

- Streams, the file system of several file systems (`MountManager`) and
  addresses of files of Flysystem are not ported.
