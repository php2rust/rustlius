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
