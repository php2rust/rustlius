-- description: Remove locked, expires_at and credentials_expire_at columns from User model
-- platform: mysql

-- up
ALTER TABLE sylius_admin_user DROP locked, DROP expires_at, DROP credentials_expire_at;
ALTER TABLE sylius_shop_user DROP locked, DROP expires_at, DROP credentials_expire_at;

-- down
ALTER TABLE sylius_admin_user ADD locked TINYINT(1) NOT NULL, ADD expires_at DATETIME DEFAULT NULL, ADD credentials_expire_at DATETIME DEFAULT NULL;
ALTER TABLE sylius_shop_user ADD locked TINYINT(1) NOT NULL, ADD expires_at DATETIME DEFAULT NULL, ADD credentials_expire_at DATETIME DEFAULT NULL;
