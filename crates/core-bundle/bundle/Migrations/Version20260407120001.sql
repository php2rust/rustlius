-- description: Add track_usage column to sylius_promotion and sylius_promotion_coupon tables (PostgreSQL).
-- platform: postgresql

-- up
ALTER TABLE sylius_promotion ADD track_usage BOOLEAN DEFAULT TRUE NOT NULL;
ALTER TABLE sylius_promotion_coupon ADD track_usage BOOLEAN DEFAULT TRUE NOT NULL;

-- down
ALTER TABLE sylius_promotion DROP track_usage;
ALTER TABLE sylius_promotion_coupon DROP track_usage;
