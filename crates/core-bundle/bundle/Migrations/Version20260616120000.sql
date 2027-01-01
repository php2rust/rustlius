-- description: Add track_usage_since column to sylius_promotion_coupon table.
-- platform: mysql

-- up
ALTER TABLE sylius_promotion_coupon ADD track_usage_since DATETIME DEFAULT NULL;

-- down
ALTER TABLE sylius_promotion_coupon DROP track_usage_since;
