-- description: Add version column to sylius_promotion and sylius_promotion_coupon tables for optimistic locking (PostgreSQL).
-- platform: postgresql

-- up
ALTER TABLE sylius_promotion ADD version INT DEFAULT 1 NOT NULL;
ALTER TABLE sylius_promotion_coupon ADD version INT DEFAULT 1 NOT NULL;

-- down
ALTER TABLE sylius_promotion DROP version;
ALTER TABLE sylius_promotion_coupon DROP version;
