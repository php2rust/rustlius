-- description: Adds minimum and maximum delivery time (in days) fields to the sylius_shipping_method table.
-- platform: mysql

-- up
ALTER TABLE sylius_shipping_method ADD min_delivery_time_days INT DEFAULT NULL, ADD max_delivery_time_days INT DEFAULT NULL;

-- down
ALTER TABLE sylius_shipping_method DROP min_delivery_time_days, DROP max_delivery_time_days;
