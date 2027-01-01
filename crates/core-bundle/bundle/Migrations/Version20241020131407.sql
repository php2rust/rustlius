-- description: Create payment request
-- platform: mysql

-- up
CREATE TABLE sylius_payment_request (hash BINARY(16) NOT NULL COMMENT '(DC2Type:uuid)', method_id INT NOT NULL, payment_id INT NOT NULL, state VARCHAR(255) NOT NULL, action VARCHAR(255) NOT NULL, payload LONGTEXT NOT NULL COMMENT '(DC2Type:object)', response_data JSON NOT NULL, created_at DATETIME NOT NULL, updated_at DATETIME DEFAULT NULL, INDEX IDX_86D904B19883967 (method_id), INDEX IDX_86D904B4C3A3BB (payment_id), PRIMARY KEY(hash)) DEFAULT CHARACTER SET utf8mb4 COLLATE `utf8mb4_unicode_ci` ENGINE = InnoDB;
ALTER TABLE sylius_payment_request ADD CONSTRAINT FK_86D904B19883967 FOREIGN KEY (method_id) REFERENCES sylius_payment_method (id) ON DELETE CASCADE;
ALTER TABLE sylius_payment_request ADD CONSTRAINT FK_86D904B4C3A3BB FOREIGN KEY (payment_id) REFERENCES sylius_payment (id);

-- down
ALTER TABLE sylius_payment_request DROP FOREIGN KEY FK_86D904B19883967;
ALTER TABLE sylius_payment_request DROP FOREIGN KEY FK_86D904B4C3A3BB;
DROP TABLE sylius_payment_request;
