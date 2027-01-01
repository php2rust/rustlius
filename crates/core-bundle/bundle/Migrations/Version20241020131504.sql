-- description: Remove encoder name and salt on user tables
-- platform: postgresql

-- up
ALTER TABLE sylius_admin_user DROP salt;
ALTER TABLE sylius_admin_user DROP encoder_name;
ALTER TABLE sylius_shop_user DROP salt;
ALTER TABLE sylius_shop_user DROP encoder_name;

-- down
ALTER TABLE sylius_shop_user ADD salt VARCHAR(255) NOT NULL;
ALTER TABLE sylius_shop_user ADD encoder_name VARCHAR(255) DEFAULT NULL;
ALTER TABLE sylius_admin_user ADD salt VARCHAR(255) NOT NULL;
ALTER TABLE sylius_admin_user ADD encoder_name VARCHAR(255) DEFAULT NULL;
