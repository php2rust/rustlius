-- description: Add track_usage_since column to sylius_promotion_coupon table (PostgreSQL).
-- platform: postgresql

-- up
ALTER TABLE sylius_promotion_coupon ADD track_usage_since TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL;

-- down
ALTER TABLE sylius_promotion_coupon DROP track_usage_since;
