-- description: Adds minimum and maximum delivery time (in days) fields to the sylius_shipping_method table (PostgreSQL).
-- platform: postgresql

-- up
ALTER TABLE sylius_shipping_method ADD min_delivery_time_days INT DEFAULT NULL;
ALTER TABLE sylius_shipping_method ADD max_delivery_time_days INT DEFAULT NULL;

-- down
ALTER TABLE sylius_shipping_method DROP min_delivery_time_days;
ALTER TABLE sylius_shipping_method DROP max_delivery_time_days;
