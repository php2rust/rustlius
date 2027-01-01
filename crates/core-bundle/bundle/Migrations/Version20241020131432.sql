-- description: Create payment request
-- platform: postgresql

-- up
CREATE TABLE sylius_payment_request (hash UUID NOT NULL, method_id INT NOT NULL, payment_id INT NOT NULL, state VARCHAR(255) NOT NULL, action VARCHAR(255) NOT NULL, payload TEXT NOT NULL, response_data JSON NOT NULL, created_at TIMESTAMP(0) WITHOUT TIME ZONE NOT NULL, updated_at TIMESTAMP(0) WITHOUT TIME ZONE DEFAULT NULL, PRIMARY KEY(hash));
CREATE INDEX IDX_86D904B19883967 ON sylius_payment_request (method_id);
CREATE INDEX IDX_86D904B4C3A3BB ON sylius_payment_request (payment_id);
COMMENT ON COLUMN sylius_payment_request.hash IS '(DC2Type:uuid)';
COMMENT ON COLUMN sylius_payment_request.payload IS '(DC2Type:object)';
ALTER TABLE sylius_payment_request ADD CONSTRAINT FK_86D904B19883967 FOREIGN KEY (method_id) REFERENCES sylius_payment_method (id) ON DELETE CASCADE NOT DEFERRABLE INITIALLY IMMEDIATE;
ALTER TABLE sylius_payment_request ADD CONSTRAINT FK_86D904B4C3A3BB FOREIGN KEY (payment_id) REFERENCES sylius_payment (id) NOT DEFERRABLE INITIALLY IMMEDIATE;

-- down
ALTER TABLE sylius_payment_request DROP CONSTRAINT FK_86D904B19883967;
ALTER TABLE sylius_payment_request DROP CONSTRAINT FK_86D904B4C3A3BB;
DROP TABLE sylius_payment_request;
