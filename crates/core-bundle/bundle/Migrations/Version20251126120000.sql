-- description: Add index on sylius_order for telemetry queries optimization (MySQL)
-- platform: mysql

-- up
-- when: table sylius_order
-- when: no index sylius_order.IDX_TELEMETRY_ORDER_STATS
CREATE INDEX IDX_TELEMETRY_ORDER_STATS ON sylius_order (checkout_completed_at, checkout_state, payment_state);

-- down
-- when: table sylius_order
-- when: index sylius_order.IDX_TELEMETRY_ORDER_STATS
DROP INDEX IDX_TELEMETRY_ORDER_STATS ON sylius_order;
