-- description: Remove locked, expires_at and credentials_expire_at columns from User model
-- platform: postgresql

-- up
ALTER TABLE sylius_admin_user DROP locked;
ALTER TABLE sylius_admin_user DROP expires_at;
ALTER TABLE sylius_admin_user DROP credentials_expire_at;
ALTER TABLE sylius_shop_user DROP locked;
ALTER TABLE sylius_shop_user DROP expires_at;
ALTER TABLE sylius_shop_user DROP credentials_expire_at;

-- down
ALTER TABLE sylius_admin_user ADD locked BOOLEAN NOT NULL;
ALTER TABLE sylius_admin_user ADD expires_at TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL;
ALTER TABLE sylius_admin_user ADD credentials_expire_at TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL;
ALTER TABLE sylius_shop_user ADD locked BOOLEAN NOT NULL;
ALTER TABLE sylius_shop_user ADD expires_at TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL;
ALTER TABLE sylius_shop_user ADD credentials_expire_at TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL;
