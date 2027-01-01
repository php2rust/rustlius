-- description: Add a way to distinguish PaymentRequest gateway from Payum one.
-- platform: mysql

-- up
ALTER TABLE sylius_gateway_config ADD use_payum TINYINT(1) DEFAULT 1 NOT NULL;

-- down
ALTER TABLE sylius_gateway_config DROP use_payum;
